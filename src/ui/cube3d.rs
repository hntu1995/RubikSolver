use crate::cube::{Color, Cube, Face, Move, Turn};
use crate::i18n::Language;
use egui::{Color32, Painter, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2};
use std::f32::consts::{FRAC_PI_2, PI};

#[derive(Debug, Clone, Copy)]
struct V3 {
    x: f32,
    y: f32,
    z: f32,
}

impl V3 {
    const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    fn add(self, o: V3) -> V3 {
        V3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    fn scale(self, s: f32) -> V3 {
        V3::new(self.x * s, self.y * s, self.z * s)
    }

    fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    fn cross(self, o: V3) -> V3 {
        V3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    fn norm(self) -> V3 {
        let len = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt().max(1e-6);
        self.scale(1.0 / len)
    }

    /// Rodrigues rotation around unit axis `k` by angle `theta` (radians).
    fn rotate_axis(self, k: V3, theta: f32) -> V3 {
        let (s, c) = theta.sin_cos();
        let k_cross_v = k.cross(self);
        let k_dot_v = k.dot(self);
        V3::new(
            self.x * c + k_cross_v.x * s + k.x * k_dot_v * (1.0 - c),
            self.y * c + k_cross_v.y * s + k.y * k_dot_v * (1.0 - c),
            self.z * c + k_cross_v.z * s + k.z * k_dot_v * (1.0 - c),
        )
    }
}

/// Camera state for the interactive 3D cube view.
#[derive(Debug, Clone)]
pub struct Camera3D {
    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    drag_distance: f32,
}

impl Default for Camera3D {
    fn default() -> Self {
        Self {
            yaw: -0.62,  // slightly left so F, R, and U are all prominently visible
            pitch: 0.46, // slightly above
            zoom: 1.0,
            drag_distance: 0.0,
        }
    }
}

impl Camera3D {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn preset_front_top(&mut self) {
        self.yaw = -0.62;
        self.pitch = 0.46;
        self.zoom = 1.0;
    }

    pub fn preset_back_bottom(&mut self) {
        self.yaw = PI - 0.62;
        self.pitch = -0.46;
        self.zoom = 1.0;
    }

    fn world_to_cam(&self, p: V3) -> V3 {
        // Yaw around world +Y, then pitch around camera X
        let (sy, cy) = self.yaw.sin_cos();
        let x1 = p.x * cy + p.z * sy;
        let z1 = -p.x * sy + p.z * cy;
        let y1 = p.y;

        let (sp, cp) = self.pitch.sin_cos();
        let y2 = y1 * cp - z1 * sp;
        let z2 = y1 * sp + z1 * cp;
        V3::new(x1, y2, z2)
    }

    fn project(&self, p: V3, center: Pos2, scale: f32) -> (Pos2, f32) {
        let cam_dist = 8.4 / self.zoom.clamp(0.6, 1.8);
        let c = self.world_to_cam(p);
        let denom = (cam_dist - c.z).max(1.2);
        let factor = (scale * 5.2) / denom;
        let sx = center.x + c.x * factor;
        let sy = center.y - c.y * factor;
        (Pos2::new(sx, sy), c.z)
    }
}

fn face_basis(face: Face) -> (V3, V3, V3) {
    match face {
        Face::U => (V3::new(0.0, 1.0, 0.0), V3::new(1.0, 0.0, 0.0), V3::new(0.0, 0.0, 1.0)),
        Face::D => (V3::new(0.0, -1.0, 0.0), V3::new(1.0, 0.0, 0.0), V3::new(0.0, 0.0, -1.0)),
        Face::F => (V3::new(0.0, 0.0, 1.0), V3::new(1.0, 0.0, 0.0), V3::new(0.0, -1.0, 0.0)),
        Face::B => (V3::new(0.0, 0.0, -1.0), V3::new(-1.0, 0.0, 0.0), V3::new(0.0, -1.0, 0.0)),
        Face::R => (V3::new(1.0, 0.0, 0.0), V3::new(0.0, 0.0, -1.0), V3::new(0.0, -1.0, 0.0)),
        Face::L => (V3::new(-1.0, 0.0, 0.0), V3::new(0.0, 0.0, 1.0), V3::new(0.0, -1.0, 0.0)),
    }
}

fn ease_in_out_cubic(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
    }
}

fn point_in_quad(pt: Pos2, quad: &[Pos2; 4]) -> bool {
    let mut pos = 0;
    let mut neg = 0;
    for i in 0..4 {
        let a = quad[i];
        let b = quad[(i + 1) % 4];
        let cross = (b.x - a.x) * (pt.y - a.y) - (b.y - a.y) * (pt.x - a.x);
        if cross >= 0.0 {
            pos += 1;
        }
        if cross <= 0.0 {
            neg += 1;
        }
    }
    pos == 4 || neg == 4
}

fn shade_rgb(rgb: [u8; 3], factor: f32) -> Color32 {
    let r = (rgb[0] as f32 * factor).clamp(0.0, 255.0) as u8;
    let g = (rgb[1] as f32 * factor).clamp(0.0, 255.0) as u8;
    let b = (rgb[2] as f32 * factor).clamp(0.0, 255.0) as u8;
    Color32::from_rgb(r, g, b)
}

struct DrawQuad {
    pts: [Pos2; 4],
    depth: f32,
    fill: Color32,
    stroke: Stroke,
    sticker_idx: Option<usize>,
    highlight: bool,
}

/// Output from rendering the interactive 3D cube.
pub struct Cube3DOutput {
    pub response: Response,
    pub clicked_sticker: Option<usize>,
}

/// Render the interactive 3D Rubik's Cube.
/// - `active_move`: if present, smoothly rotates that face layer by `anim_t` (`0.0..=1.0`).
/// - `highlight_face`: optionally draws a subtle glow + curved turn arrow for the pending/active move.
pub fn show_cube3d(
    ui: &mut Ui,
    size: Vec2,
    cube: &Cube,
    cam: &mut Camera3D,
    active_move: Option<Move>,
    anim_t: f32,
    arrow_move: Option<Move>,
    paint_mode: bool,
    selected_color: Color,
    lang: Language,
) -> Cube3DOutput {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());

    // Handle orbit dragging
    if response.drag_started() {
        cam.drag_distance = 0.0;
    }
    if response.dragged() {
        let delta = response.drag_delta();
        cam.drag_distance += delta.length();
        cam.yaw -= delta.x * 0.0085;
        cam.pitch = (cam.pitch + delta.y * 0.0085).clamp(-1.38, 1.38);
    }
    if response.double_clicked() {
        cam.reset();
    }
    // Gentle zoom with scroll wheel when hovering over the canvas
    if response.hovered() {
        let scroll = ui.input(|i| i.raw_scroll_delta.y);
        if scroll.abs() > 0.1 {
            cam.zoom = (cam.zoom + scroll * 0.0012).clamp(0.65, 1.65);
        }
    }

    let painter = ui.painter_at(rect);

    // Subtle radial-style dark vignette background
    painter.rect_filled(rect, 14.0, Color32::from_rgb(16, 19, 27));
    painter.rect_stroke(
        rect,
        14.0,
        Stroke::new(1.0_f32, Color32::from_rgb(38, 45, 62)),
        egui::StrokeKind::Inside,
    );

    let center = rect.center();
    let scale = rect.width().min(rect.height()) * 0.34;
    let light_dir = V3::new(-0.38, 0.72, 0.58).norm();

    let (anim_face, anim_angle) = if let Some(mv) = active_move {
        let eased = ease_in_out_cubic(anim_t);
        let target_angle = match mv.turn {
            Turn::Cw => -FRAC_PI_2,
            Turn::Double => -PI,
            Turn::Ccw => FRAC_PI_2,
        };
        (Some(mv.face), target_angle * eased)
    } else {
        (None, 0.0)
    };

    let anim_axis = anim_face.map(|f| face_basis(f).0);

    let mut quads: Vec<DrawQuad> = Vec::with_capacity(26 * 12);
    let cubie_half = 0.485;
    let sticker_half = 0.405;
    let sticker_eps = 0.012;
    let plastic_color = [26u8, 29, 36];

    // Iterate over all 26 outer cubies
    for cx in -1i32..=1 {
        for cy in -1i32..=1 {
            for cz in -1i32..=1 {
                if cx == 0 && cy == 0 && cz == 0 {
                    continue;
                }
                let center3 = V3::new(cx as f32, cy as f32, cz as f32);

                let in_anim_slice = anim_face.map_or(false, |f| match f {
                    Face::U => cy == 1,
                    Face::D => cy == -1,
                    Face::R => cx == 1,
                    Face::L => cx == -1,
                    Face::F => cz == 1,
                    Face::B => cz == -1,
                });

                let xform = |p: V3| -> V3 {
                    if in_anim_slice {
                        p.rotate_axis(anim_axis.unwrap(), anim_angle)
                    } else {
                        p
                    }
                };

                for face in Face::ALL {
                    let (n, r, d) = face_basis(face);
                    let f_center = center3.add(n.scale(cubie_half));
                    let rn = xform(n);
                    let cam_n = cam.world_to_cam(rn);
                    let cam_fc = cam.world_to_cam(xform(f_center));
                    // Perspective-aware back-face culling (camera is at `(0, 0, cam_dist)`)
                    let cam_dist = 8.4 / cam.zoom.clamp(0.6, 1.8);
                    let view_vec = V3::new(-cam_fc.x, -cam_fc.y, cam_dist - cam_fc.z);
                    if cam_n.dot(view_vec) <= 0.0 {
                        continue;
                    }

                    // Plastic face quad
                    let corners = [
                        f_center.add(r.scale(-cubie_half)).add(d.scale(-cubie_half)),
                        f_center.add(r.scale(cubie_half)).add(d.scale(-cubie_half)),
                        f_center.add(r.scale(cubie_half)).add(d.scale(cubie_half)),
                        f_center.add(r.scale(-cubie_half)).add(d.scale(cubie_half)),
                    ];
                    let mut pts = [Pos2::ZERO; 4];
                    let mut depth = 0.0f32;
                    for i in 0..4 {
                        let (sp, sz) = cam.project(xform(corners[i]), center, scale);
                        pts[i] = sp;
                        depth += sz;
                    }
                    depth *= 0.25;

                    let diffuse = 0.65 + 0.35 * rn.dot(light_dir).max(0.0);
                    quads.push(DrawQuad {
                        pts,
                        depth,
                        fill: shade_rgb(plastic_color, diffuse),
                        stroke: Stroke::new(1.0_f32, Color32::from_rgb(14, 16, 22)),
                        sticker_idx: None,
                        highlight: false,
                    });

                    // Determine whether this cubie face sits on the outside of the cube
                    let on_outer = match face {
                        Face::U => cy == 1,
                        Face::D => cy == -1,
                        Face::R => cx == 1,
                        Face::L => cx == -1,
                        Face::F => cz == 1,
                        Face::B => cz == -1,
                    };
                    if !on_outer {
                        continue;
                    }

                    // Compute row/col on `face` using its `(right, down)` basis
                    let col = (center3.dot(r).round() as i32 + 1) as usize;
                    let row = (center3.dot(d).round() as i32 + 1) as usize;
                    let sticker_idx = face.index() * 9 + row * 3 + col;
                    let color = cube.stickers[sticker_idx];

                    let s_center = f_center.add(n.scale(sticker_eps));
                    let s_corners = [
                        s_center.add(r.scale(-sticker_half)).add(d.scale(-sticker_half)),
                        s_center.add(r.scale(sticker_half)).add(d.scale(-sticker_half)),
                        s_center.add(r.scale(sticker_half)).add(d.scale(sticker_half)),
                        s_center.add(r.scale(-sticker_half)).add(d.scale(sticker_half)),
                    ];
                    let mut s_pts = [Pos2::ZERO; 4];
                    let mut s_depth = 0.0f32;
                    for i in 0..4 {
                        let (sp, sz) = cam.project(xform(s_corners[i]), center, scale);
                        s_pts[i] = sp;
                        s_depth += sz;
                    }
                    s_depth *= 0.25;

                    let is_active_face = arrow_move.map_or(false, |m| m.face == face);
                    let sticker_shade = 0.78 + 0.22 * rn.dot(light_dir).max(0.0);
                    quads.push(DrawQuad {
                        pts: s_pts,
                        depth: s_depth + 0.015,
                        fill: shade_rgb(color.rgb(), sticker_shade),
                        stroke: Stroke::new(
                            if is_active_face { 1.8_f32 } else { 0.8_f32 },
                            if is_active_face {
                                Color32::from_rgba_unmultiplied(255, 255, 255, 190)
                            } else {
                                Color32::from_rgba_unmultiplied(0, 0, 0, 90)
                            },
                        ),
                        sticker_idx: Some(sticker_idx),
                        highlight: is_active_face,
                    });
                }
            }
        }
    }

    // Painter's algorithm: draw farthest quads first
    quads.sort_by(|a, b| a.depth.partial_cmp(&b.depth).unwrap_or(std::cmp::Ordering::Equal));

    // Hit-test hover (front-to-back)
    let hover_pos = ui.input(|i| i.pointer.hover_pos()).filter(|p| rect.contains(*p));
    let mut hovered_sticker = None;
    if paint_mode {
        if let Some(hp) = hover_pos {
            for q in quads.iter().rev() {
                if let Some(idx) = q.sticker_idx {
                    if point_in_quad(hp, &q.pts) {
                        hovered_sticker = Some(idx);
                        break;
                    }
                }
            }
        }
    }

    for q in &quads {
        let mut stroke = q.stroke;
        if let Some(idx) = q.sticker_idx {
            if hovered_sticker == Some(idx) {
                let c = selected_color.rgb();
                stroke = Stroke::new(3.0_f32, Color32::from_rgb(c[0], c[1], c[2]));
            }
        }
        painter.add(egui::Shape::convex_polygon(
            q.pts.to_vec(),
            q.fill,
            stroke,
        ));
        if q.highlight && q.sticker_idx.is_some() {
            // Subtle crisp highlight tint on the turning face
            painter.add(egui::Shape::convex_polygon(
                q.pts.to_vec(),
                Color32::from_rgba_unmultiplied(255, 255, 255, 22),
                Stroke::NONE,
            ));
        }
    }

    // Draw face label badges on the 6 center stickers when facing camera
    for face in Face::ALL {
        let (n, _, _) = face_basis(face);
        let in_anim = anim_face == Some(face);
        let rn = if in_anim {
            n.rotate_axis(anim_axis.unwrap(), anim_angle)
        } else {
            n
        };
        let cam_n = cam.world_to_cam(rn);
        if cam_n.z > 0.25 {
            let p = n.scale(1.56);
            let rp = if in_anim {
                p.rotate_axis(anim_axis.unwrap(), anim_angle)
            } else {
                p
            };
            let (sp, _) = cam.project(rp, center, scale);
            let c_color = cube.center(face);
            let tc = c_color.text_on_rgb();
            painter.text(
                sp,
                egui::Align2::CENTER_CENTER,
                face.char().to_string(),
                egui::FontId::proportional(13.0),
                Color32::from_rgba_unmultiplied(tc[0], tc[1], tc[2], 195),
            );
        }
    }

    // Draw curved directional arrow on top of the active/next move face
    if let Some(mv) = arrow_move {
        draw_turn_arrow(&painter, mv, cam, center, scale);
    }

    // Subtle overlay hint in corner
    let hint = match (paint_mode, lang) {
        (true, Language::En) => "Drag to orbit • Click sticker to paint • Scroll to zoom",
        (false, Language::En) => "Drag to orbit • Double-click to reset • Scroll to zoom",
        (true, Language::Vi) => "Kéo để xoay góc nhìn • Bấm ô để tô màu • Cuộn để phóng to",
        (false, Language::Vi) => "Kéo để xoay góc nhìn • Nhấp đúp để đặt lại • Cuộn để phóng to",
    };
    painter.text(
        Pos2::new(rect.left() + 12.0, rect.bottom() - 10.0),
        egui::Align2::LEFT_BOTTOM,
        hint,
        egui::FontId::proportional(11.0),
        Color32::from_rgb(122, 134, 160),
    );

    // Subtle move badge on top-left of canvas when showing a turn arrow
    if let Some(mv) = arrow_move {
        let badge_rect = Rect::from_min_size(
            Pos2::new(rect.left() + 12.0, rect.top() + 12.0),
            Vec2::new(106.0, 32.0),
        );
        painter.rect_filled(badge_rect, 8.0, Color32::from_rgba_unmultiplied(24, 31, 48, 225));
        painter.rect_stroke(
            badge_rect,
            8.0,
            Stroke::new(1.5_f32, Color32::from_rgb(96, 165, 250)),
            egui::StrokeKind::Inside,
        );
        let badge_text = match lang {
            Language::En => format!("Next: {}", mv),
            Language::Vi => format!("Tiếp: {}", mv),
        };
        painter.text(
            badge_rect.center(),
            egui::Align2::CENTER_CENTER,
            badge_text,
            egui::FontId::proportional(15.0),
            Color32::from_rgb(226, 236, 255),
        );
    }

    // Detect sticker click (ignore drags)
    let mut clicked_sticker = None;
    if response.clicked() && cam.drag_distance < 6.0 {
        if let Some(pos) = response.interact_pointer_pos() {
            for q in quads.iter().rev() {
                if let Some(idx) = q.sticker_idx {
                    if point_in_quad(pos, &q.pts) {
                        clicked_sticker = Some(idx);
                        break;
                    }
                }
            }
        }
    }

    Cube3DOutput {
        response,
        clicked_sticker,
    }
}

fn draw_turn_arrow(painter: &Painter, mv: Move, cam: &Camera3D, center: Pos2, scale: f32) {
    let (n, r, d) = face_basis(mv.face);
    let offset = 1.66;
    let radius = 0.88;
    let segments = 24;

    // CW looking directly at the face means angle increases from `right` toward `down`
    let (start_a, end_a) = match mv.turn {
        Turn::Cw => (-0.55 * PI, 0.28 * PI),
        Turn::Double => (-0.75 * PI, 0.55 * PI),
        Turn::Ccw => (0.28 * PI, -0.55 * PI),
    };

    let mut pts = Vec::with_capacity(segments + 1);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let a = start_a + (end_a - start_a) * t;
        let p = n
            .scale(offset)
            .add(r.scale(a.cos() * radius))
            .add(d.scale(a.sin() * radius));
        pts.push(cam.project(p, center, scale).0);
    }

    // Dark outline for high contrast over any sticker color
    let outline_color = Color32::from_rgba_unmultiplied(12, 16, 26, 220);
    let arrow_color = Color32::from_rgb(56, 189, 248);

    for w in pts.windows(2) {
        painter.line_segment([w[0], w[1]], Stroke::new(7.0_f32, outline_color));
    }
    for w in pts.windows(2) {
        painter.line_segment([w[0], w[1]], Stroke::new(3.8_f32, arrow_color));
    }

    // Arrowhead at the end of the arc
    if pts.len() >= 2 {
        let tip = pts[pts.len() - 1];
        let prev = pts[pts.len() - 2];
        let dir = (tip - prev).normalized();
        let perp = Vec2::new(-dir.y, dir.x);
        let head_len = 14.0;
        let head_w = 8.5;
        let tri = vec![
            tip + dir * 4.0,
            tip - dir * head_len + perp * head_w,
            tip - dir * head_len - perp * head_w,
        ];
        painter.add(egui::Shape::convex_polygon(
            tri,
            arrow_color,
            Stroke::new(2.0_f32, outline_color),
        ));
    }
}
