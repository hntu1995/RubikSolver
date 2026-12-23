use crate::cube::{parse_moves, random_scramble, Color, Cube, Move, Turn};
use crate::i18n::{self, Language};
use crate::solver::{solve, warm_up_kociemba_async, Solution, SolverMethod};
use crate::ui::controls::{show_playback_bar, show_side_panel, show_top_bar, SideTab, UiActions};
use crate::ui::cube3d::{show_cube3d, Camera3D};
use crate::ui::guide::GuideFilter;
use crate::ui::net2d::show_net2d;
use crate::ui::scan_modal::ScanModal;
use egui::{Color32, RichText, Vec2};
use std::collections::VecDeque;
use std::sync::mpsc::{self, Receiver};
use std::time::Instant;

struct ActiveAnim {
    mv: Move,
    from_state: Cube,
    to_step: usize,
    started_at: Instant,
    duration_secs: f32,
}

struct DemoAnim {
    mv: Move,
    from_state: Cube,
    started_at: Instant,
    duration_secs: f32,
}

pub struct RubikApp {
    cube: Cube,
    lang: Language,
    cam: Camera3D,
    selected_color: Color,
    paint_mode: bool,
    turn_modifier: Turn,
    notation_input: String,
    notation_error: Option<String>,

    solver_method: SolverMethod,
    solving_rx: Option<Receiver<Result<Solution, String>>>,
    solve_error: Option<String>,
    solution: Option<Solution>,
    step_index: usize,
    playing: bool,
    speed: f32,
    anim: Option<ActiveAnim>,
    last_step_finished: Instant,

    demo_queue: VecDeque<Move>,
    demo_anim: Option<DemoAnim>,

    scan_modal: ScanModal,
    active_tab: SideTab,
    guide_filter: GuideFilter,
}

impl RubikApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        apply_dark_theme(&cc.egui_ctx);
        i18n::install_vietnamese_fonts(&cc.egui_ctx);
        warm_up_kociemba_async();

        Self {
            cube: Cube::solved(),
            lang: Language::Vi,
            cam: Camera3D::default(),
            selected_color: Color::White,
            paint_mode: true,
            turn_modifier: Turn::Cw,
            notation_input: String::new(),
            notation_error: None,
            solver_method: SolverMethod::Beginner,
            solving_rx: None,
            solve_error: None,
            solution: None,
            step_index: 0,
            playing: false,
            speed: 1.0,
            anim: None,
            last_step_finished: Instant::now(),
            demo_queue: VecDeque::new(),
            demo_anim: None,
            scan_modal: ScanModal::default(),
            active_tab: SideTab::Solver,
            guide_filter: GuideFilter::All,
        }
    }

    fn anim_duration(&self) -> f32 {
        (0.45 / self.speed.clamp(0.5, 3.0)).max(0.10)
    }

    fn clear_demo(&mut self) {
        self.demo_queue.clear();
        self.demo_anim = None;
    }

    fn clear_solution(&mut self) {
        self.solution = None;
        self.step_index = 0;
        self.playing = false;
        self.anim = None;
        self.solve_error = None;
        self.clear_demo();
    }

    fn start_solve(&mut self) {
        if self.solving_rx.is_some() {
            return;
        }
        self.clear_solution();
        self.active_tab = SideTab::Solver;
        let cube = self.cube;
        let method = self.solver_method;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let res = solve(&cube, method);
            let _ = tx.send(res);
        });
        self.solving_rx = Some(rx);
    }

    fn start_demo(&mut self, notation: &str) {
        if let Ok(moves) = parse_moves(notation) {
            self.clear_solution();
            self.notation_error = None;
            self.demo_queue = moves.into_iter().collect();
            self.pop_next_demo();
        }
    }

    fn pop_next_demo(&mut self) {
        if let Some(mv) = self.demo_queue.pop_front() {
            self.demo_anim = Some(DemoAnim {
                mv,
                from_state: self.cube,
                started_at: Instant::now(),
                duration_secs: self.anim_duration(),
            });
        }
    }

    fn trigger_forward_step(&mut self) {
        let Some(sol) = &self.solution else { return };
        if self.step_index >= sol.total_moves {
            self.playing = false;
            return;
        }
        let next_idx = self.step_index + 1;
        if let Some((_, _, step)) = sol.step_info(next_idx) {
            self.anim = Some(ActiveAnim {
                mv: step.mv,
                from_state: *sol.state_at(self.step_index),
                to_step: next_idx,
                started_at: Instant::now(),
                duration_secs: self.anim_duration(),
            });
        }
    }

    fn trigger_backward_step(&mut self) {
        let Some(sol) = &self.solution else { return };
        if self.step_index == 0 {
            return;
        }
        let prev_idx = self.step_index - 1;
        if let Some((_, _, step)) = sol.step_info(self.step_index) {
            self.anim = Some(ActiveAnim {
                mv: step.mv.inverse(),
                from_state: *sol.state_at(self.step_index),
                to_step: prev_idx,
                started_at: Instant::now(),
                duration_secs: self.anim_duration(),
            });
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context, actions: &mut UiActions) {
        if ctx.wants_keyboard_input() || self.scan_modal.open {
            return;
        }
        ctx.input(|i| {
            let colors = Color::ALL;
            for (k, c) in [
                (egui::Key::Num1, colors[0]),
                (egui::Key::Num2, colors[1]),
                (egui::Key::Num3, colors[2]),
                (egui::Key::Num4, colors[3]),
                (egui::Key::Num5, colors[4]),
                (egui::Key::Num6, colors[5]),
            ] {
                if i.key_pressed(k) {
                    actions.select_color = Some(c);
                }
            }
            if i.key_pressed(egui::Key::Space) {
                actions.playback_toggle = true;
            }
            if i.key_pressed(egui::Key::ArrowRight) {
                actions.playback_next = true;
            }
            if i.key_pressed(egui::Key::ArrowLeft) {
                actions.playback_prev = true;
            }
            if i.key_pressed(egui::Key::Home) {
                actions.playback_start = true;
            }
            if i.key_pressed(egui::Key::End) {
                actions.playback_end = true;
            }
        });
    }

    fn apply_actions(&mut self, actions: UiActions) {
        if let Some(new_lang) = actions.select_lang {
            self.lang = new_lang;
        }
        if actions.toggle_guide_tab {
            self.active_tab = match self.active_tab {
                SideTab::Guide => SideTab::Solver,
                SideTab::Solver => SideTab::Guide,
            };
        }
        if let Some(tab) = actions.select_tab {
            self.active_tab = tab;
        }
        if actions.open_formulas_guide {
            self.guide_filter = GuideFilter::Formulas;
            self.active_tab = SideTab::Guide;
        }
        if let Some(formula) = actions.demo_formula {
            self.start_demo(&formula);
        }
        if let Some(notation) = actions.load_notation {
            self.notation_input = notation;
            self.notation_error = None;
            self.active_tab = SideTab::Solver;
        }
        if actions.open_scanner {
            self.playing = false;
            self.clear_demo();
            self.scan_modal.open_wizard();
        }
        if actions.reset {
            self.clear_solution();
            self.cube = Cube::solved();
            self.notation_error = None;
        }
        if actions.scramble {
            self.clear_solution();
            let scr = random_scramble(20);
            let mut next = Cube::solved();
            next.apply_moves(&scr);
            self.cube = next;
            self.notation_input = crate::cube::format_moves(&scr);
            self.notation_error = None;
        }
        if let Some(c) = actions.select_color {
            self.selected_color = c;
            self.paint_mode = true;
        }
        if let Some(pm) = actions.toggle_paint_mode {
            self.paint_mode = pm;
        }
        if let Some(mv) = actions.quick_move {
            self.clear_solution();
            self.cube.apply_move(mv);
            self.notation_error = None;
        }
        if let Some(text) = actions.apply_notation {
            match parse_moves(&text) {
                Ok(moves) => {
                    self.clear_solution();
                    self.cube.apply_moves(&moves);
                    self.notation_error = None;
                }
                Err(e) => {
                    self.notation_error = Some(e);
                }
            }
        }
        if let Some(method) = actions.select_method {
            self.solver_method = method;
        }
        if actions.solve {
            self.start_solve();
        }
        if actions.clear_solution {
            self.clear_solution();
        }
        if let Some(idx) = actions.jump_to_step {
            if let Some(sol) = &self.solution {
                self.anim = None;
                self.playing = false;
                self.step_index = idx.min(sol.total_moves);
            }
        }
        if actions.playback_start {
            self.anim = None;
            self.playing = false;
            self.step_index = 0;
        }
        if actions.playback_end {
            if let Some(sol) = &self.solution {
                self.anim = None;
                self.playing = false;
                self.step_index = sol.total_moves;
            }
        }
        if actions.playback_prev && self.anim.is_none() {
            self.playing = false;
            self.trigger_backward_step();
        }
        if actions.playback_next && self.anim.is_none() {
            self.playing = false;
            self.trigger_forward_step();
        }
        if actions.playback_toggle && self.solution.is_some() {
            if self.playing {
                self.playing = false;
            } else {
                if let Some(sol) = &self.solution {
                    if self.step_index >= sol.total_moves {
                        self.step_index = 0;
                    }
                }
                self.playing = true;
                if self.anim.is_none() {
                    self.trigger_forward_step();
                }
            }
        }
    }
}

impl eframe::App for RubikApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Poll async solver worker
        if let Some(rx) = &self.solving_rx {
            match rx.try_recv() {
                Ok(Ok(sol)) => {
                    self.solving_rx = None;
                    self.solve_error = None;
                    self.step_index = 0;
                    self.playing = false;
                    self.anim = None;
                    self.solution = Some(sol);
                }
                Ok(Err(err)) => {
                    self.solving_rx = None;
                    self.solve_error = Some(err);
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.solving_rx = None;
                    self.solve_error = Some("Solver thread exited unexpectedly.".to_string());
                }
            }
        }

        // Advance active solution animation OR formula demo animation
        let mut anim_display_move = None;
        let mut anim_t = 0.0f32;
        if let Some(anim) = &self.anim {
            let elapsed = anim.started_at.elapsed().as_secs_f32();
            if elapsed >= anim.duration_secs {
                let to = anim.to_step;
                self.anim = None;
                self.step_index = to;
                self.last_step_finished = Instant::now();
                if let Some(sol) = &self.solution {
                    if to >= sol.total_moves {
                        self.playing = false;
                    }
                }
            } else {
                anim_display_move = Some(anim.mv);
                anim_t = elapsed / anim.duration_secs;
                ctx.request_repaint();
            }
        } else if let Some(demo) = &self.demo_anim {
            let elapsed = demo.started_at.elapsed().as_secs_f32();
            if elapsed >= demo.duration_secs {
                let finished_mv = demo.mv;
                self.demo_anim = None;
                self.cube.apply_move(finished_mv);
                self.pop_next_demo();
            } else {
                anim_display_move = Some(demo.mv);
                anim_t = elapsed / demo.duration_secs;
                ctx.request_repaint();
            }
        } else if self.playing {
            let pause_secs = (0.14 / self.speed.clamp(0.5, 3.0)).max(0.03);
            if self.last_step_finished.elapsed().as_secs_f32() >= pause_secs {
                self.trigger_forward_step();
            }
            ctx.request_repaint();
        }

        let mut actions = UiActions::default();
        self.handle_shortcuts(ctx, &mut actions);

        // Top toolbar
        egui::TopBottomPanel::top("top_bar")
            .exact_height(46.0)
            .show(ctx, |ui| {
                ui.add_space(6.0);
                show_top_bar(ui, &self.cube, self.lang, self.active_tab, &mut actions);
            });

        // Bottom playback bar (when a solution is loaded)
        if let Some(sol) = &self.solution {
            egui::TopBottomPanel::bottom("playback_bar")
                .exact_height(44.0)
                .show(ctx, |ui| {
                    ui.add_space(6.0);
                    show_playback_bar(
                        ui,
                        sol,
                        self.step_index,
                        self.playing,
                        &mut self.speed,
                        self.lang,
                        &mut actions,
                    );
                });
        }

        let display_cube: Cube = if let Some(anim) = &self.anim {
            anim.from_state
        } else if let Some(demo) = &self.demo_anim {
            demo.from_state
        } else if let Some(sol) = &self.solution {
            *sol.state_at(self.step_index)
        } else {
            self.cube
        };

        let arrow_move: Option<Move> = if let Some(mv) = anim_display_move {
            Some(mv)
        } else if let Some(sol) = &self.solution {
            sol.step_info(self.step_index + 1).map(|(_, _, s)| s.mv)
        } else {
            None
        };

        let paint_enabled =
            self.paint_mode && self.solution.is_none() && self.demo_anim.is_none();

        // Right panel: Solver | Dedicated Formula Guide
        egui::SidePanel::right("side_panel")
            .default_width(420.0)
            .width_range(350.0..=560.0)
            .resizable(true)
            .show(ctx, |ui| {
                show_side_panel(
                    ui,
                    &self.cube,
                    self.lang,
                    self.active_tab,
                    &mut self.guide_filter,
                    self.selected_color,
                    paint_enabled,
                    &mut self.notation_input,
                    self.notation_error.as_deref(),
                    &mut self.turn_modifier,
                    self.solver_method,
                    self.solving_rx.is_some(),
                    self.solve_error.as_deref(),
                    self.solution.as_ref(),
                    self.step_index,
                    &mut actions,
                );
            });

        // Central panel: Interactive 3D cube + compact 2D unfolded net below
        egui::CentralPanel::default().show(ctx, |ui| {
            let avail = ui.available_size();
            let net_cell = ((avail.x - 40.0) / 14.5).clamp(11.0, 20.0);
            let net_h = net_cell * 9.0 + 36.0;
            let cube_h = (avail.y - net_h - 42.0).max(240.0);

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(match self.lang {
                        Language::En => "3D View",
                        Language::Vi => "Mô hình 3D",
                    })
                    .size(12.5)
                    .strong()
                    .color(Color32::from_rgb(148, 163, 184)),
                );
                if ui
                    .small_button(match self.lang {
                        Language::En => "Front-Top",
                        Language::Vi => "Trước-Trên",
                    })
                    .clicked()
                {
                    self.cam.preset_front_top();
                }
                if ui
                    .small_button(match self.lang {
                        Language::En => "Back-Bottom",
                        Language::Vi => "Sau-Dưới",
                    })
                    .clicked()
                {
                    self.cam.preset_back_bottom();
                }
                if ui
                    .small_button(match self.lang {
                        Language::En => "Reset Camera",
                        Language::Vi => "Đặt lại góc nhìn",
                    })
                    .clicked()
                {
                    self.cam.reset();
                }
            });

            let out3d = show_cube3d(
                ui,
                Vec2::new(avail.x, cube_h),
                &display_cube,
                &mut self.cam,
                anim_display_move,
                anim_t,
                arrow_move,
                paint_enabled,
                self.selected_color,
                self.lang,
            );
            if let Some(idx) = out3d.clicked_sticker {
                if paint_enabled {
                    self.cube.stickers[idx] = self.selected_color;
                    self.clear_solution();
                }
            }

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(match self.lang {
                        Language::En => "2D Unfolded Net",
                        Language::Vi => "Sơ đồ trải phẳng 2D",
                    })
                    .size(12.5)
                    .strong()
                    .color(Color32::from_rgb(148, 163, 184)),
                );
                if !paint_enabled && self.solution.is_some() {
                    ui.label(
                        RichText::new(match self.lang {
                            Language::En => "(viewing solution — click Clear to edit stickers)",
                            Language::Vi => "(đang xem lời giải — nhấn Xóa lời giải để sửa màu)",
                        })
                        .size(11.0)
                        .color(Color32::from_rgb(100, 116, 139)),
                    );
                }
            });
            ui.vertical_centered(|ui| {
                if let Some(idx) = show_net2d(
                    ui,
                    &display_cube,
                    net_cell,
                    self.selected_color,
                    paint_enabled,
                    arrow_move.map(|m| m.face),
                ) {
                    if paint_enabled {
                        self.cube.stickers[idx] = self.selected_color;
                        self.clear_solution();
                    }
                }
            });
        });

        // Webcam scan modal
        if self.scan_modal.open {
            if let Some(scanned) = self.scan_modal.show(ctx, self.lang) {
                self.clear_solution();
                self.cube = scanned;
                self.notation_error = None;
            }
            if self.scan_modal.is_streaming() {
                ctx.request_repaint();
            }
        }

        self.apply_actions(actions);
    }
}

fn apply_dark_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = Color32::from_rgb(13, 17, 25);
    visuals.window_fill = Color32::from_rgb(17, 22, 33);
    visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(24, 30, 44);
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(33, 41, 58);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(47, 58, 82);
    visuals.widgets.active.bg_fill = Color32::from_rgb(56, 189, 248);
    visuals.selection.bg_fill = Color32::from_rgb(37, 99, 235);
    ctx.set_visuals(visuals);
}
