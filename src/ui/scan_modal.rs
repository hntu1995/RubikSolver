use crate::cube::{validate_cube, Color, Cube, Face};
use crate::i18n::{self, Language};
use crate::scanner::{
    classify_all_faces_calibrated, classify_preview_face, list_cameras, sample_grid_rgb,
    CameraInfoSummary, CameraStream, RectNorm,
};
use crate::ui::net2d::show_net2d;
use egui::{Color32, ColorImage, Context, Pos2, Rect, RichText, Stroke, TextureHandle, Vec2};

/// Guided capture order in standard WCA orientation:
/// Front (Green) → Right (Red) → Back (Blue) → Left (Orange) → Up (White) → Down (Yellow).
const CAPTURE_ORDER: [Face; 6] = [Face::F, Face::R, Face::B, Face::L, Face::U, Face::D];

pub struct ScanModal {
    pub open: bool,
    cameras: Vec<CameraInfoSummary>,
    selected_cam_idx: usize,
    camera_error: Option<String>,
    stream: Option<CameraStream>,
    video_tex: Option<TextureHandle>,
    capture_step: usize, // 0..6 capture, 6 = review & apply
    captured_samples: [Option<[[u8; 3]; 9]>; 6], // indexed by Face::index()
    review_cube: Cube,
    review_color: Color,
}

impl Default for ScanModal {
    fn default() -> Self {
        Self {
            open: false,
            cameras: Vec::new(),
            selected_cam_idx: 0,
            camera_error: None,
            stream: None,
            video_tex: None,
            capture_step: 0,
            captured_samples: [None; 6],
            review_cube: Cube::solved(),
            review_color: Color::White,
        }
    }
}

impl ScanModal {
    pub fn open_wizard(&mut self) {
        self.open = true;
        self.capture_step = 0;
        self.captured_samples = [None; 6];
        self.review_cube = Cube::solved();
        self.refresh_cameras();
    }

    pub fn close(&mut self) {
        self.stop_stream();
        self.open = false;
    }

    pub fn is_streaming(&self) -> bool {
        self.stream.as_ref().map_or(false, |s| s.is_running())
    }

    fn refresh_cameras(&mut self) {
        match list_cameras() {
            Ok(list) => {
                self.camera_error = if list.is_empty() {
                    Some("No webcam devices detected. Connect a camera and click Refresh.".to_string())
                } else {
                    None
                };
                self.cameras = list;
                self.selected_cam_idx = 0;
            }
            Err(e) => {
                self.cameras.clear();
                self.camera_error = Some(e);
            }
        }
    }

    fn start_stream(&mut self) {
        self.stop_stream();
        if let Some(cam) = self.cameras.get(self.selected_cam_idx) {
            self.camera_error = None;
            self.stream = Some(CameraStream::start(cam.index));
        } else {
            self.camera_error = Some("No camera selected.".to_string());
        }
    }

    fn stop_stream(&mut self) {
        if let Some(mut s) = self.stream.take() {
            s.stop();
        }
    }

    /// Render the modal dialog. Returns `Some(Cube)` if the user clicks "Apply to Cube".
    pub fn show(&mut self, ctx: &Context, lang: Language) -> Option<Cube> {
        if !self.open {
            return None;
        }

        let mut applied_cube: Option<Cube> = None;
        let mut keep_open = self.open;

        let win_title = match lang {
            Language::En => "Scan Rubik's Cube with Webcam",
            Language::Vi => "Quét khối Rubik bằng Webcam",
        };

        egui::Window::new(win_title)
            .open(&mut keep_open)
            .collapsible(false)
            .resizable(true)
            .default_size(Vec2::new(660.0, 580.0))
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                // Progress header pills
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (i, face) in CAPTURE_ORDER.iter().copied().enumerate() {
                        let done = self.captured_samples[face.index()].is_some();
                        let active = self.capture_step == i;
                        let bg = if active {
                            Color32::from_rgb(37, 99, 235)
                        } else if done {
                            Color32::from_rgb(22, 101, 52)
                        } else {
                            Color32::from_rgb(40, 48, 66)
                        };
                        let label = format!(
                            "{} ({})",
                            face.char(),
                            i18n::color_name(face.default_color(), lang)
                        );
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(label).size(11.5).color(Color32::WHITE),
                                )
                                .fill(bg),
                            )
                            .clicked()
                        {
                            self.capture_step = i;
                        }
                    }
                    let review_ready = self.captured_samples.iter().all(|s| s.is_some());
                    let rev_bg = if self.capture_step == 6 {
                        Color32::from_rgb(37, 99, 235)
                    } else if review_ready {
                        Color32::from_rgb(14, 116, 144)
                    } else {
                        Color32::from_rgb(36, 42, 56)
                    };
                    let rev_label = match lang {
                        Language::En => "Review",
                        Language::Vi => "Xem lại",
                    };
                    if ui
                        .add_enabled(
                            review_ready,
                            egui::Button::new(
                                RichText::new(rev_label).size(11.5).color(Color32::WHITE),
                            )
                            .fill(rev_bg),
                        )
                        .clicked()
                    {
                        self.calibrate_review_cube();
                        self.capture_step = 6;
                    }
                });

                ui.separator();

                if self.capture_step < 6 {
                    self.show_capture_step(ctx, ui, lang);
                } else if let Some(c) = self.show_review_step(ui, lang) {
                    applied_cube = Some(c);
                }
            });

        if !keep_open || applied_cube.is_some() {
            self.close();
        }
        applied_cube
    }

    fn show_capture_step(&mut self, ctx: &Context, ui: &mut egui::Ui, lang: Language) {
        let target_face = CAPTURE_ORDER[self.capture_step];
        let hint = i18n::capture_instruction(target_face, lang);

        // Camera toolbar
        ui.horizontal(|ui| {
            ui.label(match lang {
                Language::En => "Camera:",
                Language::Vi => "Thiết bị:",
            });
            let selected_name = self
                .cameras
                .get(self.selected_cam_idx)
                .map(|c| c.name.as_str())
                .unwrap_or(match lang {
                    Language::En => "None",
                    Language::Vi => "Chưa có",
                });
            egui::ComboBox::from_id_salt("cam_picker")
                .selected_text(selected_name)
                .show_ui(ui, |ui| {
                    for (i, cam) in self.cameras.iter().enumerate() {
                        ui.selectable_value(&mut self.selected_cam_idx, i, &cam.name);
                    }
                });
            if ui
                .button(match lang {
                    Language::En => "Refresh",
                    Language::Vi => "Làm mới",
                })
                .clicked()
            {
                self.refresh_cameras();
            }
            if self.is_streaming() {
                if ui
                    .button(match lang {
                        Language::En => "Stop",
                        Language::Vi => "Dừng",
                    })
                    .clicked()
                {
                    self.stop_stream();
                }
            } else if ui
                .add_enabled(
                    !self.cameras.is_empty(),
                    egui::Button::new(match lang {
                        Language::En => "Start Camera",
                        Language::Vi => "Bật Camera",
                    }),
                )
                .clicked()
            {
                self.start_stream();
            }
        });

        // Orientation instruction banner
        egui::Frame::new()
            .fill(Color32::from_rgb(24, 34, 54))
            .corner_radius(8.0)
            .inner_margin(8.0)
            .show(ui, |ui| {
                let heading = match lang {
                    Language::En => format!(
                        "Step {}/6 — Scan {} ({} center)",
                        self.capture_step + 1,
                        i18n::face_name(target_face, lang),
                        i18n::color_name(target_face.default_color(), lang)
                    ),
                    Language::Vi => format!(
                        "Bước {}/6 — Chụp {} (tâm {})",
                        self.capture_step + 1,
                        i18n::face_name(target_face, lang),
                        i18n::color_name(target_face.default_color(), lang)
                    ),
                };
                ui.label(
                    RichText::new(heading)
                        .strong()
                        .color(Color32::from_rgb(125, 211, 252)),
                );
                ui.label(RichText::new(hint).size(12.5));
            });

        // Surface any camera error gracefully
        if let Some(err) = self
            .stream
            .as_ref()
            .and_then(|s| s.last_error())
            .or_else(|| self.camera_error.clone())
        {
            ui.colored_label(Color32::from_rgb(248, 113, 113), err);
        }

        // Video preview canvas
        let preview_size = Vec2::new(ui.available_width().min(560.0), 310.0);
        let (preview_rect, _) = ui.allocate_exact_size(preview_size, egui::Sense::hover());
        let painter = ui.painter_at(preview_rect);
        painter.rect_filled(preview_rect, 8.0, Color32::from_rgb(15, 18, 26));

        let mut latest_samples: Option<[[u8; 3]; 9]> = None;

        if let Some(frame) = self.stream.as_ref().and_then(|s| s.latest_frame()) {
            let color_img =
                ColorImage::from_rgb([frame.width as usize, frame.height as usize], &frame.rgb);
            let tex = self.video_tex.get_or_insert_with(|| {
                ctx.load_texture(
                    "webcam_preview",
                    color_img.clone(),
                    egui::TextureOptions::LINEAR,
                )
            });
            tex.set(color_img, egui::TextureOptions::LINEAR);

            let aspect = frame.width as f32 / frame.height.max(1) as f32;
            let mut draw_w = preview_rect.width();
            let mut draw_h = draw_w / aspect;
            if draw_h > preview_rect.height() {
                draw_h = preview_rect.height();
                draw_w = draw_h * aspect;
            }
            let draw_rect = Rect::from_center_size(preview_rect.center(), Vec2::new(draw_w, draw_h));
            painter.image(
                tex.id(),
                draw_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );

            let roi = RectNorm::centered_square(frame.width, frame.height, 0.56);
            let samples = sample_grid_rgb(&frame.rgb, frame.width, frame.height, roi);
            let preview_colors = classify_preview_face(&samples);
            latest_samples = Some(samples);

            let grid_rect = Rect::from_min_size(
                Pos2::new(
                    draw_rect.left() + roi.x * draw_rect.width(),
                    draw_rect.top() + roi.y * draw_rect.height(),
                ),
                Vec2::new(roi.w * draw_rect.width(), roi.h * draw_rect.height()),
            );

            painter.rect_stroke(
                grid_rect,
                4.0,
                Stroke::new(2.0_f32, Color32::from_rgb(56, 189, 248)),
                egui::StrokeKind::Inside,
            );

            let cell_w = grid_rect.width() / 3.0;
            let cell_h = grid_rect.height() / 3.0;
            for r in 0..3 {
                for c in 0..3 {
                    let cr = Rect::from_min_size(
                        Pos2::new(
                            grid_rect.left() + c as f32 * cell_w,
                            grid_rect.top() + r as f32 * cell_h,
                        ),
                        Vec2::new(cell_w, cell_h),
                    );
                    painter.rect_stroke(
                        cr,
                        2.0,
                        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 160)),
                        egui::StrokeKind::Inside,
                    );
                    let rgb = preview_colors[r * 3 + c].rgb();
                    painter.circle_filled(
                        cr.center(),
                        (cell_w.min(cell_h) * 0.22).clamp(6.0, 16.0),
                        Color32::from_rgb(rgb[0], rgb[1], rgb[2]),
                    );
                    painter.circle_stroke(
                        cr.center(),
                        (cell_w.min(cell_h) * 0.22).clamp(6.0, 16.0),
                        Stroke::new(1.5_f32, Color32::BLACK),
                    );
                }
            }
        } else {
            let msg = match (self.is_streaming(), lang) {
                (true, Language::En) => "Starting camera stream...",
                (false, Language::En) => "Click \"Start Camera\" to begin scanning",
                (true, Language::Vi) => "Đang khởi động luồng camera...",
                (false, Language::Vi) => "Nhấn \"Bật Camera\" để bắt đầu quét",
            };
            painter.text(
                preview_rect.center(),
                egui::Align2::CENTER_CENTER,
                msg,
                egui::FontId::proportional(14.0),
                Color32::from_rgb(148, 163, 184),
            );
        }

        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let can_capture = latest_samples.is_some();
            let enter_pressed = ui.input(|i| i.key_pressed(egui::Key::Enter));
            let capture_label = match lang {
                Language::En => "Capture Face",
                Language::Vi => "Chụp mặt này",
            };
            if ui
                .add_enabled(
                    can_capture,
                    egui::Button::new(RichText::new(capture_label).strong())
                        .fill(Color32::from_rgb(37, 99, 235))
                        .min_size(Vec2::new(130.0, 32.0)),
                )
                .clicked()
                || (can_capture && enter_pressed)
            {
                if let Some(samples) = latest_samples {
                    self.captured_samples[target_face.index()] = Some(samples);
                    if self.captured_samples.iter().all(|s| s.is_some()) {
                        self.calibrate_review_cube();
                        self.capture_step = 6;
                    } else if self.capture_step < 5 {
                        self.capture_step += 1;
                    }
                }
            }

            if let Some(existing) = self.captured_samples[target_face.index()] {
                ui.label(
                    RichText::new(match lang {
                        Language::En => "Captured:",
                        Language::Vi => "Đã chụp:",
                    })
                    .size(12.0),
                );
                for c in classify_preview_face(&existing) {
                    let rgb = c.rgb();
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                    ui.painter()
                        .rect_filled(r, 3.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                }
            }
        });
    }

    fn calibrate_review_cube(&mut self) {
        let mut all = [[[128u8; 3]; 9]; 6];
        for i in 0..6 {
            if let Some(s) = self.captured_samples[i] {
                all[i] = s;
            }
        }
        let stickers = classify_all_faces_calibrated(&all);
        self.review_cube = Cube { stickers };
    }

    fn show_review_step(&mut self, ui: &mut egui::Ui, lang: Language) -> Option<Cube> {
        ui.label(
            RichText::new(match lang {
                Language::En => "Review Calibrated Scan (click any sticker to fix)",
                Language::Vi => "Kiểm tra kết quả quét (bấm vào ô bất kỳ để chỉnh màu nếu sai)",
            })
            .strong()
            .color(Color32::from_rgb(186, 230, 253)),
        );

        ui.horizontal(|ui| {
            ui.label(match lang {
                Language::En => "Fix color:",
                Language::Vi => "Chọn màu sửa:",
            });
            for color in Color::ALL {
                let rgb = color.rgb();
                let (rect, resp) =
                    ui.allocate_exact_size(Vec2::new(28.0, 24.0), egui::Sense::click());
                ui.painter()
                    .rect_filled(rect, 5.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                if self.review_color == color {
                    ui.painter().rect_stroke(
                        rect,
                        5.0,
                        Stroke::new(2.5_f32, Color32::from_rgb(56, 189, 248)),
                        egui::StrokeKind::Inside,
                    );
                }
                if resp.on_hover_text(i18n::color_name(color, lang)).clicked() {
                    self.review_color = color;
                }
            }
        });

        ui.add_space(6.0);
        if let Some(idx) = show_net2d(ui, &self.review_cube, 28.0, self.review_color, true, None) {
            self.review_cube.stickers[idx] = self.review_color;
        }

        ui.add_space(8.0);
        let validation = validate_cube(&self.review_cube);
        match &validation {
            Ok(_) => {
                ui.colored_label(
                    Color32::from_rgb(134, 239, 172),
                    match lang {
                        Language::En => "Scan is valid & solvable! Click Apply to Cube.",
                        Language::Vi => "Dữ liệu quét hợp lệ! Nhấn \"Áp dụng vào khối\" để giải.",
                    },
                );
            }
            Err(e) => {
                ui.colored_label(
                    Color32::from_rgb(248, 113, 113),
                    match lang {
                        Language::En => format!("Needs fix: {e}"),
                        Language::Vi => {
                            format!("Cần sửa: {}", i18n::validation_error_text(e, lang))
                        }
                    },
                );
            }
        }

        let mut apply = None;
        ui.horizontal(|ui| {
            if ui
                .button(match lang {
                    Language::En => "Re-calibrate",
                    Language::Vi => "Cân chỉnh lại",
                })
                .clicked()
            {
                self.calibrate_review_cube();
            }
            if ui
                .add_enabled(
                    validation.is_ok(),
                    egui::Button::new(
                        RichText::new(match lang {
                            Language::En => "Apply to Cube",
                            Language::Vi => "Áp dụng vào khối",
                        })
                        .strong(),
                    )
                    .fill(Color32::from_rgb(22, 163, 74))
                    .min_size(Vec2::new(140.0, 32.0)),
                )
                .clicked()
            {
                apply = Some(self.review_cube);
            }
        });
        apply
    }
}
