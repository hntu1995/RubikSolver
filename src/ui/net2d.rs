use crate::cube::{Color, Cube, Face};
use egui::{Color32, Pos2, Rect, Sense, Stroke, Ui, Vec2};

/// Render an interactive 2D unfolded cube net (`U` above `F`, `L-F-R-B`, `D` below `F`).
/// Returns `Some(facelet_index)` if a sticker was clicked.
pub fn show_net2d(
    ui: &mut Ui,
    cube: &Cube,
    cell_size: f32,
    selected_color: Color,
    paint_enabled: bool,
    highlight_face: Option<Face>,
) -> Option<usize> {
    let gap = 2.0;
    let face_gap = 6.0;
    let face_span = cell_size * 3.0 + gap * 2.0;
    let total_w = face_span * 4.0 + face_gap * 3.0;
    let total_h = face_span * 3.0 + face_gap * 2.0;

    let (rect, _resp) = ui.allocate_exact_size(Vec2::new(total_w, total_h), Sense::hover());
    let painter = ui.painter_at(rect);

    let layout: [(Face, usize, usize); 6] = [
        (Face::U, 1, 0),
        (Face::L, 0, 1),
        (Face::F, 1, 1),
        (Face::R, 2, 1),
        (Face::B, 3, 1),
        (Face::D, 1, 2),
    ];

    let mut clicked = None;

    for (face, gx, gy) in layout {
        let fx = rect.left() + gx as f32 * (face_span + face_gap);
        let fy = rect.top() + gy as f32 * (face_span + face_gap);
        let face_rect = Rect::from_min_size(Pos2::new(fx, fy), Vec2::splat(face_span));

        let is_hl = highlight_face == Some(face);
        painter.rect_filled(
            face_rect.expand(2.5),
            5.0,
            if is_hl {
                Color32::from_rgba_unmultiplied(56, 189, 248, 80)
            } else {
                Color32::from_rgb(18, 22, 32)
            },
        );
        if is_hl {
            painter.rect_stroke(
                face_rect.expand(2.5),
                5.0,
                Stroke::new(1.5_f32, Color32::from_rgb(56, 189, 248)),
                egui::StrokeKind::Inside,
            );
        }

        for row in 0..3 {
            for col in 0..3 {
                let idx = face.index() * 9 + row * 3 + col;
                let sx = fx + col as f32 * (cell_size + gap);
                let sy = fy + row as f32 * (cell_size + gap);
                let s_rect = Rect::from_min_size(Pos2::new(sx, sy), Vec2::splat(cell_size));

                let sense = if paint_enabled {
                    Sense::click()
                } else {
                    Sense::hover()
                };
                let id = ui.id().with(("net2d_sticker", idx));
                let resp = ui.interact(s_rect, id, sense);

                let rgb = cube.stickers[idx].rgb();
                painter.rect_filled(s_rect, 3.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));

                let border = if resp.hovered() && paint_enabled {
                    let sc = selected_color.rgb();
                    Stroke::new(2.4_f32, Color32::from_rgb(sc[0], sc[1], sc[2]))
                } else {
                    Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 120))
                };
                painter.rect_stroke(s_rect, 3.0, border, egui::StrokeKind::Inside);

                // Center sticker displays the face letter
                if row == 1 && col == 1 {
                    let tc = cube.stickers[idx].text_on_rgb();
                    painter.text(
                        s_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        face.char().to_string(),
                        egui::FontId::proportional((cell_size * 0.56).max(9.0)),
                        Color32::from_rgba_unmultiplied(tc[0], tc[1], tc[2], 210),
                    );
                }

                if resp.clicked() && paint_enabled {
                    clicked = Some(idx);
                }
            }
        }
    }

    clicked
}
