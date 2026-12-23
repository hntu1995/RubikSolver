use crate::cube::{Color, Face};
use crate::i18n::{self, FormulaSpec, Language, StageKind};
use egui::{Color32, RichText, Stroke, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuideFilter {
    All,
    Notation,
    Formulas,
    Roadmap,
}

#[derive(Debug, Default)]
pub struct GuideActions {
    pub demo_formula: Option<String>,
    pub load_notation: Option<String>,
}

/// Dedicated bilingual Formula & Notation Guide rendered inside the right-hand side panel.
pub fn show_guide_section(ui: &mut Ui, lang: Language, filter: &mut GuideFilter) -> GuideActions {
    let mut actions = GuideActions::default();

    // Category filter chips
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
        let tabs = [
            (
                GuideFilter::All,
                match lang {
                    Language::En => "All",
                    Language::Vi => "Tất cả",
                },
            ),
            (
                GuideFilter::Formulas,
                match lang {
                    Language::En => "Formulas (8)",
                    Language::Vi => "Công thức (8)",
                },
            ),
            (
                GuideFilter::Notation,
                match lang {
                    Language::En => "Notation",
                    Language::Vi => "Ký hiệu",
                },
            ),
            (
                GuideFilter::Roadmap,
                match lang {
                    Language::En => "7-Stage Guide",
                    Language::Vi => "Lộ trình 7 bước",
                },
            ),
        ];
        for (value, label) in tabs {
            let active = *filter == value;
            let btn = egui::Button::new(
                RichText::new(label)
                    .size(11.5)
                    .strong()
                    .color(if active {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(186, 200, 224)
                    }),
            )
            .fill(if active {
                Color32::from_rgb(14, 116, 144)
            } else {
                Color32::from_rgb(30, 38, 54)
            })
            .corner_radius(6.0);
            if ui.add(btn).clicked() {
                *filter = value;
            }
        }
    });

    ui.add_space(4.0);

    egui::ScrollArea::vertical()
        .id_salt("guide_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 10.0;

            if matches!(*filter, GuideFilter::All | GuideFilter::Notation) {
                show_notation_card(ui, lang);
            }

            if matches!(*filter, GuideFilter::All | GuideFilter::Formulas) {
                let heading = match lang {
                    Language::En => "Solving Formulas Cheat Sheet",
                    Language::Vi => "Bảng tra Công thức Giải Rubik",
                };
                ui.label(
                    RichText::new(heading)
                        .size(14.0)
                        .strong()
                        .color(Color32::from_rgb(125, 211, 252)),
                );
                for spec in i18n::FORMULAS {
                    show_formula_card(ui, spec, lang, &mut actions);
                }
            }

            if matches!(*filter, GuideFilter::All | GuideFilter::Roadmap) {
                show_roadmap_card(ui, lang);
                show_kociemba_card(ui, lang);
            }
        });

    actions
}

fn show_notation_card(ui: &mut Ui, lang: Language) {
    guide_card(
        ui,
        match lang {
            Language::En => "Face Notation & Turn Modifiers",
            Language::Vi => "Ký hiệu 6 mặt & Quy ước chiều xoay",
        },
        |ui| {
            egui::Grid::new("guide_faces_grid")
                .striped(true)
                .spacing([14.0, 5.0])
                .show(ui, |ui| {
                    for face in Face::ALL {
                        let c = face.default_color();
                        let rgb = c.rgb();
                        ui.label(
                            RichText::new(face.char().to_string())
                                .monospace()
                                .strong()
                                .size(14.0)
                                .color(Color32::from_rgb(125, 211, 252)),
                        );
                        ui.label(RichText::new(i18n::face_name(face, lang)).size(12.0));
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::new(16.0, 12.0), egui::Sense::hover());
                        ui.painter()
                            .rect_filled(rect, 3.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
                        ui.label(RichText::new(i18n::color_name(c, lang)).size(12.0));
                        ui.end_row();
                    }
                });

            ui.separator();

            let mods = match lang {
                Language::En => [
                    ("R", "90° clockwise (looking directly at that face)."),
                    ("R'", "90° counter-clockwise (prime / inverse move)."),
                    ("R2", "180° half turn (either direction gives the same result)."),
                ],
                Language::Vi => [
                    ("R", "Xoay 90° theo chiều kim đồng hồ (nhìn thẳng vào mặt đó)."),
                    ("R'", "Xoay 90° ngược chiều kim đồng hồ (dấu ' là xoay ngược)."),
                    ("R2", "Xoay 180° nửa vòng (chiều nào cũng cho kết quả giống nhau)."),
                ],
            };
            for (tok, desc) in mods {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    token_pill(ui, tok, false);
                    ui.label(RichText::new(desc).size(12.0));
                });
            }

            ui.add_space(2.0);
            ui.label(
                RichText::new(match lang {
                    Language::En => "Holding tip: keep White on top (or bottom when solving) and Green facing you as Front unless instructed otherwise.",
                    Language::Vi => "Mẹo cầm khối: giữ mặt Trắng ở trên (hoặc dưới đáy khi giải tầng 1) và mặt Xanh lá hướng về mình làm Mặt Trước.",
                })
                .size(11.5)
                .italics()
                .color(Color32::from_rgb(148, 163, 184)),
            );
        },
    );
}

fn show_formula_card(
    ui: &mut Ui,
    spec: &FormulaSpec,
    lang: Language,
    actions: &mut GuideActions,
) {
    egui::Frame::new()
        .fill(Color32::from_rgb(22, 28, 42))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(44, 56, 80)))
        .corner_radius(10.0)
        .inner_margin(10.0)
        .show(ui, |ui| {
            // Header row: Stage badge + Formula Name
            ui.horizontal_wrapped(|ui| {
                egui::Frame::new()
                    .fill(Color32::from_rgb(30, 64, 120))
                    .corner_radius(5.0)
                    .inner_margin(egui::Margin::symmetric(6, 2))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(spec.stage_label(lang))
                                .size(11.0)
                                .strong()
                                .color(Color32::from_rgb(219, 234, 254)),
                        );
                    });
                ui.label(
                    RichText::new(spec.name(lang))
                        .size(13.0)
                        .strong()
                        .color(Color32::from_rgb(241, 245, 249)),
                );
            });

            ui.add_space(5.0);

            // Formula token pills
            egui::Frame::new()
                .fill(Color32::from_rgb(15, 23, 38))
                .corner_radius(7.0)
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                        for tok in spec.tokens {
                            token_pill(ui, tok, false);
                        }
                    });
                });

            ui.add_space(5.0);

            // When / Effect / Memory rhythm
            labeled_row(
                ui,
                match lang {
                    Language::En => "When to use: ",
                    Language::Vi => "Khi nào dùng: ",
                },
                Color32::from_rgb(125, 211, 252),
                spec.when(lang),
            );
            labeled_row(
                ui,
                match lang {
                    Language::En => "What it does: ",
                    Language::Vi => "Tác dụng: ",
                },
                Color32::from_rgb(134, 239, 172),
                spec.effect(lang),
            );
            labeled_row(
                ui,
                match lang {
                    Language::En => "Memory rhythm: ",
                    Language::Vi => "Mẹo nhớ nhịp: ",
                },
                Color32::from_rgb(253, 224, 71),
                spec.memory(lang),
            );

            ui.add_space(6.0);

            // Interactive Demo & Load buttons
            ui.horizontal(|ui| {
                let demo_label = match lang {
                    Language::En => "Demo on 3D",
                    Language::Vi => "Mô phỏng 3D",
                };
                if ui
                    .add(
                        egui::Button::new(
                            RichText::new(demo_label)
                                .size(11.5)
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(Color32::from_rgb(14, 116, 144)),
                    )
                    .on_hover_text(match lang {
                        Language::En => "Animate this formula step-by-step on the 3D cube",
                        Language::Vi => "Chạy hoạt ảnh từng bước của công thức này trên khối 3D",
                    })
                    .clicked()
                {
                    actions.demo_formula = Some(spec.notation.to_string());
                }

                let load_label = match lang {
                    Language::En => "Load into Input",
                    Language::Vi => "Nạp vào ô nhập",
                };
                if ui
                    .add(egui::Button::new(RichText::new(load_label).size(11.5)))
                    .on_hover_text(match lang {
                        Language::En => "Copy this formula into the move notation box",
                        Language::Vi => "Sao chép công thức vào ô nhập chuỗi công thức",
                    })
                    .clicked()
                {
                    actions.load_notation = Some(spec.notation.to_string());
                }
            });
        });
}

fn show_roadmap_card(ui: &mut Ui, lang: Language) {
    guide_card(
        ui,
        match lang {
            Language::En => "7-Stage Beginner Roadmap",
            Language::Vi => "Lộ trình 7 bước giải cơ bản (Layer-by-Layer)",
        },
        |ui| {
            let stages = [
                StageKind::WhiteCross { base: Color::White },
                StageKind::WhiteCorners { base: Color::White },
                StageKind::MiddleEdges,
                StageKind::TopCross { top: Color::Yellow },
                StageKind::AlignTopCross { top: Color::Yellow },
                StageKind::PositionTopCorners { top: Color::Yellow },
                StageKind::OrientTopCorners { top: Color::Yellow },
            ];
            for kind in stages {
                egui::Frame::new()
                    .fill(Color32::from_rgb(16, 21, 33))
                    .corner_radius(6.0)
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(i18n::stage_name(kind, lang))
                                .size(12.5)
                                .strong()
                                .color(Color32::from_rgb(125, 211, 252)),
                        );
                        ui.label(RichText::new(i18n::stage_goal(kind, lang)).size(11.5));
                        ui.label(
                            RichText::new(format!(
                                "{}{}",
                                match lang {
                                    Language::En => "Formula: ",
                                    Language::Vi => "Công thức: ",
                                },
                                i18n::stage_formula_summary(kind, lang)
                            ))
                            .monospace()
                            .size(11.0)
                            .color(Color32::from_rgb(253, 224, 71)),
                        );
                        ui.label(
                            RichText::new(i18n::stage_tip(kind, lang))
                                .size(11.0)
                                .italics()
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                    });
            }
        },
    );
}

fn show_kociemba_card(ui: &mut Ui, lang: Language) {
    guide_card(
        ui,
        match lang {
            Language::En => "Optimal Solver (Kociemba Two-Phase)",
            Language::Vi => "Thuật toán Tối ưu (Kociemba 2 pha)",
        },
        |ui| {
            for kind in [StageKind::KociembaPhase1, StageKind::KociembaPhase2] {
                ui.label(
                    RichText::new(i18n::stage_name(kind, lang))
                        .size(12.5)
                        .strong()
                        .color(Color32::from_rgb(196, 181, 253)),
                );
                ui.label(
                    RichText::new(i18n::stage_formula_summary(kind, lang))
                        .monospace()
                        .size(11.0)
                        .color(Color32::from_rgb(253, 224, 71)),
                );
                ui.label(RichText::new(i18n::stage_goal(kind, lang)).size(11.5));
                ui.add_space(2.0);
            }
            ui.label(
                RichText::new(match lang {
                    Language::En => "Instead of fixed human algorithms, Kociemba searches for the shortest path in ≤ 22 moves — great for checking the fastest solve!",
                    Language::Vi => "Thay vì dùng các công thức cố định cho người mới, Kociemba tìm kiếm lời giải ngắn nhất ≤ 22 bước — rất hữu ích để tham khảo cách giải siêu tốc!",
                })
                .size(11.5)
                .italics()
                .color(Color32::from_rgb(148, 163, 184)),
            );
        },
    );
}

pub fn token_pill(ui: &mut Ui, token: &str, active: bool) {
    let (bg, fg, border) = if active {
        (
            Color32::from_rgb(14, 165, 233),
            Color32::WHITE,
            Stroke::new(1.5_f32, Color32::from_rgb(186, 230, 253)),
        )
    } else {
        (
            Color32::from_rgb(33, 44, 66),
            Color32::from_rgb(226, 232, 240),
            Stroke::new(1.0_f32, Color32::from_rgb(56, 72, 102)),
        )
    };
    egui::Frame::new()
        .fill(bg)
        .stroke(border)
        .corner_radius(5.0)
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(
                RichText::new(token)
                    .monospace()
                    .size(12.5)
                    .strong()
                    .color(fg),
            );
        });
}

fn labeled_row(ui: &mut Ui, prefix: &str, color: Color32, text: &str) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label(RichText::new(prefix).size(11.5).strong().color(color));
        ui.label(
            RichText::new(text)
                .size(11.5)
                .color(Color32::from_rgb(226, 232, 240)),
        );
    });
}

fn guide_card(ui: &mut Ui, title: &str, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(Color32::from_rgb(22, 27, 39))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(40, 49, 68)))
        .corner_radius(10.0)
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.label(
                RichText::new(title)
                    .size(13.5)
                    .strong()
                    .color(Color32::from_rgb(226, 232, 240)),
            );
            ui.add_space(4.0);
            add_contents(ui);
        });
}
