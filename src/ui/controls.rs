use crate::cube::{validate_cube, Color, Cube, Face, Move, Turn};
use crate::i18n::{self, Language, StageKind};
use crate::solver::{Solution, SolverMethod};
use crate::ui::guide::{self, token_pill, GuideFilter};
use egui::{Color32, RichText, Stroke, Ui, Vec2};

/// Active tab inside the right-hand side panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SideTab {
    Solver,
    Guide,
}

/// Actions triggered by UI controls.
#[derive(Debug, Default)]
pub struct UiActions {
    pub scramble: bool,
    pub reset: bool,
    pub open_scanner: bool,
    pub toggle_guide_tab: bool,
    pub select_tab: Option<SideTab>,
    pub open_formulas_guide: bool,
    pub demo_formula: Option<String>,
    pub load_notation: Option<String>,
    pub select_lang: Option<Language>,
    pub select_color: Option<Color>,
    pub apply_notation: Option<String>,
    pub quick_move: Option<Move>,
    pub select_method: Option<SolverMethod>,
    pub solve: bool,
    pub jump_to_step: Option<usize>,
    pub playback_start: bool,
    pub playback_prev: bool,
    pub playback_toggle: bool,
    pub playback_next: bool,
    pub playback_end: bool,
    pub toggle_paint_mode: Option<bool>,
    pub clear_solution: bool,
}

/// Top toolbar with branding, live cube validity badge, language toggle, and primary actions.
pub fn show_top_bar(
    ui: &mut Ui,
    cube: &Cube,
    lang: Language,
    active_tab: SideTab,
    actions: &mut UiActions,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;

        ui.label(
            RichText::new("RubikSolver")
                .size(19.0)
                .strong()
                .color(Color32::from_rgb(241, 245, 249)),
        );
        let subtitle = match lang {
            Language::En => "3D Step-by-Step",
            Language::Vi => "Giải 3D từng bước",
        };
        ui.label(
            RichText::new(subtitle)
                .size(12.0)
                .color(Color32::from_rgb(148, 163, 184)),
        );

        ui.separator();

        // Live validity badge
        match validate_cube(cube) {
            Ok(_) if cube.is_solved() => {
                badge(
                    ui,
                    match lang {
                        Language::En => "Solved",
                        Language::Vi => "Đã giải xong",
                    },
                    Color32::from_rgb(22, 101, 52),
                    Color32::from_rgb(187, 247, 208),
                );
            }
            Ok(_) => {
                badge(
                    ui,
                    match lang {
                        Language::En => "Valid & Solvable",
                        Language::Vi => "Hợp lệ — Có thể giải",
                    },
                    Color32::from_rgb(20, 83, 45),
                    Color32::from_rgb(134, 239, 172),
                );
            }
            Err(err) => {
                badge(
                    ui,
                    &i18n::validation_error_text(&err, lang),
                    Color32::from_rgb(127, 29, 29),
                    Color32::from_rgb(254, 202, 202),
                );
            }
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // Language pill switcher
            for option in [Language::En, Language::Vi] {
                let active = lang == option;
                let btn = egui::Button::new(
                    RichText::new(option.display_name())
                        .size(11.5)
                        .strong()
                        .color(if active {
                            Color32::WHITE
                        } else {
                            Color32::from_rgb(148, 163, 184)
                        }),
                )
                .fill(if active {
                    Color32::from_rgb(37, 99, 235)
                } else {
                    Color32::from_rgb(30, 38, 54)
                });
                if ui.add(btn).clicked() && !active {
                    actions.select_lang = Some(option);
                }
            }

            ui.separator();

            let guide_active = active_tab == SideTab::Guide;
            let guide_btn = egui::Button::new(
                RichText::new(match lang {
                    Language::En => "Guide",
                    Language::Vi => "Hướng dẫn",
                })
                .strong()
                .color(if guide_active {
                    Color32::WHITE
                } else {
                    Color32::from_rgb(226, 232, 240)
                }),
            )
            .fill(if guide_active {
                Color32::from_rgb(14, 116, 144)
            } else {
                Color32::from_rgb(33, 41, 58)
            });
            if ui
                .add(guide_btn)
                .on_hover_text(match lang {
                    Language::En => "Open the dedicated Formula & Notation Guide section",
                    Language::Vi => "Mở mục Hướng dẫn & Bảng tra Công thức riêng",
                })
                .clicked()
            {
                actions.toggle_guide_tab = true;
            }

            if ui
                .button(
                    RichText::new(match lang {
                        Language::En => "Scan Webcam",
                        Language::Vi => "Quét Camera",
                    })
                    .strong(),
                )
                .on_hover_text(match lang {
                    Language::En => "Capture all 6 faces with your webcam",
                    Language::Vi => "Chụp đủ 6 mặt Rubik bằng webcam",
                })
                .clicked()
            {
                actions.open_scanner = true;
            }
            if ui
                .button(match lang {
                    Language::En => "Reset Solved",
                    Language::Vi => "Đặt lại",
                })
                .on_hover_text(match lang {
                    Language::En => "Reset cube back to standard solved state",
                    Language::Vi => "Đưa khối Rubik về trạng thái đã giải",
                })
                .clicked()
            {
                actions.reset = true;
            }
            if ui
                .button(match lang {
                    Language::En => "Scramble",
                    Language::Vi => "Trộn khối",
                })
                .on_hover_text(match lang {
                    Language::En => "Apply a random 20-move WCA scramble",
                    Language::Vi => "Áp dụng chuỗi trộn ngẫu nhiên 20 bước chuẩn WCA",
                })
                .clicked()
            {
                actions.scramble = true;
            }
        });
    });
}

fn badge(ui: &mut Ui, text: &str, bg: Color32, fg: Color32) {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(6.0)
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.0).color(fg));
        });
}

/// Right-hand side panel containing the segmented tabs (`Solver` | `Formula Guide`).
#[allow(clippy::too_many_arguments)]
pub fn show_side_panel(
    ui: &mut Ui,
    cube: &Cube,
    lang: Language,
    active_tab: SideTab,
    guide_filter: &mut GuideFilter,
    selected_color: Color,
    paint_mode: bool,
    notation_input: &mut String,
    notation_error: Option<&str>,
    turn_modifier: &mut Turn,
    solver_method: SolverMethod,
    solving: bool,
    solve_error: Option<&str>,
    solution: Option<&Solution>,
    step_index: usize,
    actions: &mut UiActions,
) {
    // Segmented tab bar
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let half_w = (ui.available_width() - 6.0) * 0.5;
        for (tab, label) in [
            (
                SideTab::Solver,
                match lang {
                    Language::En => "Solver",
                    Language::Vi => "Giải Rubik",
                },
            ),
            (
                SideTab::Guide,
                match lang {
                    Language::En => "Formula Guide",
                    Language::Vi => "Công thức & HD",
                },
            ),
        ] {
            let active = active_tab == tab;
            let btn = egui::Button::new(
                RichText::new(label)
                    .size(13.0)
                    .strong()
                    .color(if active {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(148, 163, 184)
                    }),
            )
            .fill(if active {
                if tab == SideTab::Guide {
                    Color32::from_rgb(14, 116, 144)
                } else {
                    Color32::from_rgb(37, 99, 235)
                }
            } else {
                Color32::from_rgb(24, 30, 44)
            })
            .min_size(Vec2::new(half_w, 30.0))
            .corner_radius(7.0);
            if ui.add(btn).clicked() && !active {
                actions.select_tab = Some(tab);
            }
        }
    });
    ui.add_space(4.0);
    ui.separator();

    match active_tab {
        SideTab::Guide => {
            let g_act = guide::show_guide_section(ui, lang, guide_filter);
            if g_act.demo_formula.is_some() {
                actions.demo_formula = g_act.demo_formula;
            }
            if g_act.load_notation.is_some() {
                actions.load_notation = g_act.load_notation;
            }
        }
        SideTab::Solver => {
            show_solver_tab(
                ui,
                cube,
                lang,
                selected_color,
                paint_mode,
                notation_input,
                notation_error,
                turn_modifier,
                solver_method,
                solving,
                solve_error,
                solution,
                step_index,
                actions,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn show_solver_tab(
    ui: &mut Ui,
    cube: &Cube,
    lang: Language,
    selected_color: Color,
    paint_mode: bool,
    notation_input: &mut String,
    notation_error: Option<&str>,
    turn_modifier: &mut Turn,
    solver_method: SolverMethod,
    solving: bool,
    solve_error: Option<&str>,
    solution: Option<&Solution>,
    step_index: usize,
    actions: &mut UiActions,
) {
    egui::ScrollArea::vertical()
        .id_salt("solver_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 10.0;

            // --- Input Section ---
            section_card(
                ui,
                match lang {
                    Language::En => "Cube Input",
                    Language::Vi => "Nhập trạng thái khối",
                },
                |ui| {
                    ui.horizontal(|ui| {
                        let mut pm = paint_mode;
                        let painter_label = match lang {
                            Language::En => "Sticker Painter",
                            Language::Vi => "Tô màu từng ô",
                        };
                        if ui
                            .toggle_value(&mut pm, painter_label)
                            .on_hover_text(match lang {
                                Language::En => "Click stickers on the 3D cube or 2D net to paint",
                                Language::Vi => "Bấm trực tiếp lên khối 3D hoặc sơ đồ 2D để đổi màu ô",
                            })
                            .changed()
                        {
                            actions.toggle_paint_mode = Some(pm);
                        }
                        ui.label(
                            RichText::new(match lang {
                                Language::En => "Keys 1–6 pick color",
                                Language::Vi => "Phím 1–6 chọn màu",
                            })
                            .size(11.0)
                            .color(Color32::from_rgb(148, 163, 184)),
                        );
                    });

                    // Color palette swatches with counts
                    let counts = cube.color_counts();
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                        for (i, color) in Color::ALL.iter().copied().enumerate() {
                            let rgb = color.rgb();
                            let count = counts[color.index()];
                            let selected = selected_color == color;
                            let count_ok = count == 9;
                            let btn_size = Vec2::new(54.0, 42.0);
                            let (rect, resp) =
                                ui.allocate_exact_size(btn_size, egui::Sense::click());
                            let fill = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                            let stroke = if selected {
                                Stroke::new(3.0_f32, Color32::from_rgb(56, 189, 248))
                            } else {
                                Stroke::new(
                                    1.0_f32,
                                    Color32::from_rgba_unmultiplied(255, 255, 255, 70),
                                )
                            };
                            ui.painter().rect_filled(rect, 7.0, fill);
                            ui.painter()
                                .rect_stroke(rect, 7.0, stroke, egui::StrokeKind::Inside);

                            let tc = color.text_on_rgb();
                            let txt_col = Color32::from_rgb(tc[0], tc[1], tc[2]);
                            ui.painter().text(
                                egui::Pos2::new(rect.center().x, rect.top() + 13.0),
                                egui::Align2::CENTER_CENTER,
                                format!("[{}] {}", i + 1, i18n::color_short(color, lang)),
                                egui::FontId::proportional(11.0),
                                txt_col,
                            );
                            ui.painter().text(
                                egui::Pos2::new(rect.center().x, rect.bottom() - 11.0),
                                egui::Align2::CENTER_CENTER,
                                format!("{count}/9"),
                                egui::FontId::proportional(11.0),
                                if count_ok {
                                    txt_col
                                } else {
                                    Color32::from_rgb(255, 40, 40)
                                },
                            );

                            if resp.on_hover_text(i18n::color_name(color, lang)).clicked() {
                                actions.select_color = Some(color);
                            }
                        }
                    });

                    ui.separator();

                    // Quick face turn buttons
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(match lang {
                                Language::En => "Turn:",
                                Language::Vi => "Kiểu xoay:",
                            })
                            .size(12.0),
                        );
                        ui.selectable_value(
                            turn_modifier,
                            Turn::Cw,
                            match lang {
                                Language::En => "90° CW",
                                Language::Vi => "90° Thuận",
                            },
                        );
                        ui.selectable_value(
                            turn_modifier,
                            Turn::Ccw,
                            match lang {
                                Language::En => "' CCW",
                                Language::Vi => "' Ngược",
                            },
                        );
                        ui.selectable_value(
                            turn_modifier,
                            Turn::Double,
                            match lang {
                                Language::En => "2 (180°)",
                                Language::Vi => "2 (Nửa vòng)",
                            },
                        );
                    });

                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        for face in Face::ALL {
                            let mv = Move::new(face, *turn_modifier);
                            if ui
                                .add_sized(
                                    [48.0, 28.0],
                                    egui::Button::new(RichText::new(mv.to_string()).strong()),
                                )
                                .on_hover_text(i18n::move_action(mv, lang))
                                .clicked()
                            {
                                actions.quick_move = Some(mv);
                            }
                        }
                    });

                    ui.separator();

                    // Singmaster notation input
                    ui.label(
                        RichText::new(match lang {
                            Language::En => "Move notation (e.g. R U R' U' F2):",
                            Language::Vi => "Nhập chuỗi công thức (vd: R U R' U' F2):",
                        })
                        .size(12.0)
                        .color(Color32::from_rgb(203, 213, 225)),
                    );
                    ui.horizontal(|ui| {
                        let resp = ui.add(
                            egui::TextEdit::singleline(notation_input)
                                .hint_text("R U R' U'")
                                .desired_width(ui.available_width() - 72.0),
                        );
                        let enter =
                            resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        let apply_label = match lang {
                            Language::En => "Apply",
                            Language::Vi => "Áp dụng",
                        };
                        if ui.button(apply_label).clicked() || enter {
                            if !notation_input.trim().is_empty() {
                                actions.apply_notation = Some(notation_input.clone());
                            }
                        }
                    });
                    if let Some(err) = notation_error {
                        ui.colored_label(Color32::from_rgb(248, 113, 113), err);
                    }
                },
            );

            // --- Solver Section ---
            section_card(
                ui,
                match lang {
                    Language::En => "Step-by-Step Solver",
                    Language::Vi => "Thuật toán giải từng bước",
                },
                |ui| {
                    for method in [SolverMethod::Beginner, SolverMethod::Kociemba] {
                        let selected = solver_method == method;
                        let text = format!(
                            "{}\n{}",
                            i18n::solver_method_name(method, lang),
                            i18n::solver_method_subtitle(method, lang)
                        );
                        if ui
                            .add(egui::RadioButton::new(
                                selected,
                                RichText::new(text).size(12.5),
                            ))
                            .clicked()
                        {
                            actions.select_method = Some(method);
                        }
                    }

                    ui.add_space(4.0);
                    let is_valid = validate_cube(cube).is_ok();
                    ui.horizontal(|ui| {
                        let solve_label = match (solving, lang) {
                            (true, Language::En) => "Solving...",
                            (false, Language::En) => "Solve Cube",
                            (true, Language::Vi) => "Đang giải...",
                            (false, Language::Vi) => "Giải Rubik",
                        };
                        let solve_btn = egui::Button::new(
                            RichText::new(solve_label)
                                .size(14.0)
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(if is_valid && !solving {
                            Color32::from_rgb(37, 99, 235)
                        } else {
                            Color32::from_rgb(51, 65, 85)
                        })
                        .min_size(Vec2::new(140.0, 34.0));

                        if ui.add_enabled(is_valid && !solving, solve_btn).clicked() {
                            actions.solve = true;
                        }
                        if solving {
                            ui.spinner();
                        }
                        if solution.is_some()
                            && ui
                                .button(match lang {
                                    Language::En => "Clear",
                                    Language::Vi => "Xóa lời giải",
                                })
                                .clicked()
                        {
                            actions.clear_solution = true;
                        }
                    });

                    if let Some(err) = solve_error {
                        ui.colored_label(Color32::from_rgb(248, 113, 113), err);
                    }
                },
            );

            // --- Active Step Explanation Card & Stages ---
            if let Some(sol) = solution {
                show_current_step_card(ui, sol, step_index, lang, actions);
                show_stages_list(ui, sol, step_index, lang, actions);
            }
        });
}

fn show_current_step_card(
    ui: &mut Ui,
    sol: &Solution,
    step_index: usize,
    lang: Language,
    actions: &mut UiActions,
) {
    let bg = Color32::from_rgb(24, 34, 54);
    let border = Color32::from_rgb(56, 189, 248);

    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.2_f32, border))
        .corner_radius(10.0)
        .inner_margin(12.0)
        .show(ui, |ui| {
            if sol.total_moves == 0 {
                ui.label(
                    RichText::new(match lang {
                        Language::En => "Already Solved!",
                        Language::Vi => "Khối Rubik đã được giải xong!",
                    })
                    .size(15.0)
                    .strong()
                    .color(Color32::from_rgb(134, 239, 172)),
                );
                ui.label(match lang {
                    Language::En => "This cube is already in its solved state.",
                    Language::Vi => "Tất cả 6 mặt đã khớp màu hoàn chỉnh.",
                });
                return;
            }

            if step_index == 0 {
                ui.label(
                    RichText::new(match lang {
                        Language::En => {
                            format!("Ready — {} moves ({} ms)", sol.total_moves, sol.elapsed_ms)
                        }
                        Language::Vi => {
                            format!("Sẵn sàng — {} bước ({} ms)", sol.total_moves, sol.elapsed_ms)
                        }
                    })
                    .size(14.0)
                    .strong()
                    .color(Color32::from_rgb(186, 230, 253)),
                );
                ui.label(
                    RichText::new(match lang {
                        Language::En => "Press Play (Space) or Next (→) to begin stepping through the solution.",
                        Language::Vi => "Nhấn Phát (Space) hoặc Tiếp (→) để bắt đầu xem hướng dẫn từng bước.",
                    })
                    .size(12.0)
                    .color(Color32::from_rgb(203, 213, 225)),
                );
                if let Some((si, _, next_step)) = sol.step_info(1) {
                    let st = &sol.stages[si];
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(match lang {
                            Language::En => format!(
                                "First step: {} ({})",
                                next_step.mv,
                                st.localized_name(lang)
                            ),
                            Language::Vi => format!(
                                "Bước đầu tiên: {} ({})",
                                next_step.mv,
                                st.localized_name(lang)
                            ),
                        })
                        .size(12.0)
                        .color(Color32::from_rgb(125, 211, 252)),
                    );
                }
                return;
            }

            if let Some((stage_idx, step_in_stage, step)) = sol.step_info(step_index) {
                let stage = &sol.stages[stage_idx];
                ui.horizontal(|ui| {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(14, 116, 144))
                        .corner_radius(8.0)
                        .inner_margin(egui::Margin::symmetric(12, 6))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(step.mv.to_string())
                                    .size(22.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            );
                        });
                    ui.vertical(|ui| {
                        let counter = match lang {
                            Language::En => format!(
                                "Move {}/{} (Stage move {}/{})",
                                step_index,
                                sol.total_moves,
                                step_in_stage + 1,
                                stage.steps.len()
                            ),
                            Language::Vi => format!(
                                "Bước {}/{} (Trong phần này: {}/{})",
                                step_index,
                                sol.total_moves,
                                step_in_stage + 1,
                                stage.steps.len()
                            ),
                        };
                        ui.label(
                            RichText::new(counter)
                                .size(12.0)
                                .strong()
                                .color(Color32::from_rgb(125, 211, 252)),
                        );
                        ui.label(
                            RichText::new(stage.localized_name(lang))
                                .size(13.0)
                                .strong()
                                .color(Color32::from_rgb(241, 245, 249)),
                        );
                    });
                });

                ui.add_space(6.0);

                // 1) Action
                ui.label(
                    RichText::new(step.localized_action(lang))
                        .size(13.5)
                        .strong()
                        .color(Color32::from_rgb(248, 250, 252)),
                );

                // 2) Active Formula Box
                if let Some(formula) = step.formula() {
                    ui.add_space(2.0);
                    egui::Frame::new()
                        .fill(Color32::from_rgb(16, 26, 46))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(56, 128, 180)))
                        .corner_radius(7.0)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                let label = match lang {
                                    Language::En => "Active Formula:",
                                    Language::Vi => "Công thức đang áp dụng:",
                                };
                                ui.label(
                                    RichText::new(label)
                                        .size(11.5)
                                        .strong()
                                        .color(Color32::from_rgb(125, 211, 252)),
                                );
                                ui.label(
                                    RichText::new(formula.name(lang))
                                        .size(11.5)
                                        .strong()
                                        .color(Color32::from_rgb(241, 245, 249)),
                                );
                                if let Some((k, n)) = step.formula_step {
                                    let step_badge = match lang {
                                        Language::En => format!("(Step {k}/{n})"),
                                        Language::Vi => format!("(Nhịp {k}/{n})"),
                                    };
                                    ui.label(
                                        RichText::new(step_badge)
                                            .size(11.0)
                                            .color(Color32::from_rgb(253, 224, 71)),
                                    );
                                }
                            });
                            ui.add_space(3.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                                let active_pos = step.formula_step.map(|(k, _)| k as usize);
                                for (idx, tok) in formula.tokens.iter().enumerate() {
                                    token_pill(ui, tok, active_pos == Some(idx + 1));
                                }
                            });
                            ui.add_space(3.0);
                            ui.label(
                                RichText::new(formula.memory(lang))
                                    .size(11.0)
                                    .italics()
                                    .color(Color32::from_rgb(203, 213, 225)),
                            );
                            if ui
                                .small_button(match lang {
                                    Language::En => "View in Formula Guide →",
                                    Language::Vi => "Xem trong Hướng dẫn Công thức →",
                                })
                                .clicked()
                            {
                                actions.open_formulas_guide = true;
                            }
                        });
                } else if matches!(
                    stage.kind,
                    StageKind::KociembaPhase1 | StageKind::KociembaPhase2
                ) {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(28, 25, 52))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(124, 98, 198)))
                        .corner_radius(7.0)
                        .inner_margin(egui::Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(i18n::stage_formula_summary(stage.kind, lang))
                                    .monospace()
                                    .size(11.5)
                                    .color(Color32::from_rgb(221, 214, 254)),
                            );
                        });
                }

                // 3) Intuitive Hand/Visual Guide callout
                egui::Frame::new()
                    .fill(Color32::from_rgb(17, 45, 66))
                    .corner_radius(6.0)
                    .inner_margin(egui::Margin::symmetric(8, 5))
                    .show(ui, |ui| {
                        let prefix = match lang {
                            Language::En => "How to turn: ",
                            Language::Vi => "Cách xoay tay: ",
                        };
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            ui.label(
                                RichText::new(prefix)
                                    .size(12.0)
                                    .strong()
                                    .color(Color32::from_rgb(125, 211, 252)),
                            );
                            ui.label(
                                RichText::new(step.localized_hand_guide(lang))
                                    .size(12.0)
                                    .color(Color32::from_rgb(224, 242, 254)),
                            );
                        });
                    });

                // 4) Why this move
                let why_prefix = match lang {
                    Language::En => "Why: ",
                    Language::Vi => "Giải thích: ",
                };
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label(
                        RichText::new(why_prefix)
                            .size(12.0)
                            .strong()
                            .color(Color32::from_rgb(253, 224, 71)),
                    );
                    ui.label(
                        RichText::new(step.localized_reason(lang))
                            .size(12.0)
                            .color(Color32::from_rgb(226, 232, 240)),
                    );
                });

                ui.separator();

                // 5) Stage Goal & Tip
                let goal_prefix = match lang {
                    Language::En => "Goal: ",
                    Language::Vi => "Mục tiêu: ",
                };
                ui.label(
                    RichText::new(format!("{goal_prefix}{}", stage.localized_goal(lang)))
                        .size(11.5)
                        .color(Color32::from_rgb(148, 163, 184)),
                );
                let tip_prefix = match lang {
                    Language::En => "Tip: ",
                    Language::Vi => "Mẹo nhớ: ",
                };
                ui.label(
                    RichText::new(format!("{tip_prefix}{}", stage.localized_tip(lang)))
                        .size(11.5)
                        .italics()
                        .color(Color32::from_rgb(148, 163, 184)),
                );
            }
        });
}

fn show_stages_list(
    ui: &mut Ui,
    sol: &Solution,
    step_index: usize,
    lang: Language,
    actions: &mut UiActions,
) {
    let active_stage = sol.step_info(step_index).map(|(si, _, _)| si);
    let title = match lang {
        Language::En => format!(
            "Stages ({}) — {} moves in {} ms",
            sol.stages.len(),
            sol.total_moves,
            sol.elapsed_ms
        ),
        Language::Vi => format!(
            "Các giai đoạn ({}) — {} bước trong {} ms",
            sol.stages.len(),
            sol.total_moves,
            sol.elapsed_ms
        ),
    };

    section_card(ui, &title, |ui| {
        let mut global_idx = 0usize;
        for (si, stage) in sol.stages.iter().enumerate() {
            let is_active = active_stage == Some(si);
            let header = format!("{} ({})", stage.localized_name(lang), stage.steps.len());
            egui::CollapsingHeader::new(
                RichText::new(header).strong().color(if is_active {
                    Color32::from_rgb(125, 211, 252)
                } else {
                    Color32::from_rgb(226, 232, 240)
                }),
            )
            .id_salt(("stage", si))
            .default_open(is_active || sol.stages.len() <= 3 || si == 0)
            .show(ui, |ui| {
                // Concise formula summary pill right above the stage's move pills
                egui::Frame::new()
                    .fill(Color32::from_rgb(17, 24, 39))
                    .corner_radius(5.0)
                    .inner_margin(egui::Margin::symmetric(6, 3))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{}{}",
                                match lang {
                                    Language::En => "Formula: ",
                                    Language::Vi => "Công thức: ",
                                },
                                i18n::stage_formula_summary(stage.kind, lang)
                            ))
                            .monospace()
                            .size(11.0)
                            .color(Color32::from_rgb(253, 224, 71)),
                        );
                    });
                ui.add_space(3.0);

                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                    for step in &stage.steps {
                        global_idx += 1;
                        let idx = global_idx;
                        let is_current = idx == step_index;
                        let is_done = idx < step_index;
                        let (bg, fg) = if is_current {
                            (Color32::from_rgb(14, 165, 233), Color32::WHITE)
                        } else if is_done {
                            (
                                Color32::from_rgb(30, 58, 48),
                                Color32::from_rgb(134, 239, 172),
                            )
                        } else {
                            (
                                Color32::from_rgb(36, 44, 62),
                                Color32::from_rgb(203, 213, 225),
                            )
                        };
                        let btn = egui::Button::new(
                            RichText::new(step.mv.to_string()).color(fg).strong(),
                        )
                        .fill(bg)
                        .min_size(Vec2::new(34.0, 24.0));
                        let tip = if let Some(f) = step.formula() {
                            format!(
                                "{}\n[{}] {}\n{}",
                                step.localized_action(lang),
                                f.notation,
                                f.name(lang),
                                step.localized_reason(lang)
                            )
                        } else {
                            format!(
                                "{}\n{}",
                                step.localized_action(lang),
                                step.localized_reason(lang)
                            )
                        };
                        if ui.add(btn).on_hover_text(tip).clicked() {
                            actions.jump_to_step = Some(idx);
                        }
                    }
                });
            });
            if !is_active && sol.stages.len() > 3 && si != 0 {
                let expected = sol.stages[..=si].iter().map(|s| s.steps.len()).sum::<usize>();
                global_idx = expected;
            }
        }
    });
}

/// Bottom playback controls bar shown when a solution is loaded.
pub fn show_playback_bar(
    ui: &mut Ui,
    sol: &Solution,
    step_index: usize,
    playing: bool,
    speed: &mut f32,
    lang: Language,
    actions: &mut UiActions,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;

        if ui
            .add_enabled(step_index > 0, egui::Button::new("|<"))
            .on_hover_text(match lang {
                Language::En => "Start (Home)",
                Language::Vi => "Về đầu (Home)",
            })
            .clicked()
        {
            actions.playback_start = true;
        }
        if ui
            .add_enabled(step_index > 0, egui::Button::new("<"))
            .on_hover_text(match lang {
                Language::En => "Previous step (←)",
                Language::Vi => "Bước trước (←)",
            })
            .clicked()
        {
            actions.playback_prev = true;
        }
        let play_label = match (playing, lang) {
            (true, Language::En) => "Pause",
            (false, Language::En) => "Play",
            (true, Language::Vi) => "Tạm dừng",
            (false, Language::Vi) => "Phát",
        };
        if ui
            .add_enabled(
                sol.total_moves > 0,
                egui::Button::new(RichText::new(play_label).strong())
                    .min_size(Vec2::new(72.0, 24.0)),
            )
            .on_hover_text(match lang {
                Language::En => "Play / Pause (Space)",
                Language::Vi => "Phát / Tạm dừng (Space)",
            })
            .clicked()
        {
            actions.playback_toggle = true;
        }
        if ui
            .add_enabled(step_index < sol.total_moves, egui::Button::new(">"))
            .on_hover_text(match lang {
                Language::En => "Next step (→)",
                Language::Vi => "Bước tiếp (→)",
            })
            .clicked()
        {
            actions.playback_next = true;
        }
        if ui
            .add_enabled(step_index < sol.total_moves, egui::Button::new(">|"))
            .on_hover_text(match lang {
                Language::En => "End (End)",
                Language::Vi => "Đến cuối (End)",
            })
            .clicked()
        {
            actions.playback_end = true;
        }

        ui.separator();

        // Scrubber slider
        let mut s = step_index;
        let max_s = sol.total_moves.max(1);
        let slider = egui::Slider::new(&mut s, 0..=max_s)
            .text(format!("/ {}", sol.total_moves))
            .show_value(true);
        if ui.add_enabled(sol.total_moves > 0, slider).changed() {
            actions.jump_to_step = Some(s.min(sol.total_moves));
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(
                egui::Slider::new(speed, 0.5..=3.0)
                    .fixed_decimals(1)
                    .suffix("×")
                    .text(match lang {
                        Language::En => "Speed",
                        Language::Vi => "Tốc độ",
                    }),
            );
        });
    });
}

fn section_card(ui: &mut Ui, title: &str, add_contents: impl FnOnce(&mut Ui)) {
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
