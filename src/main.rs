#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rubik_solver::ui::RubikApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RubikSolver — 3D Step-by-Step")
            .with_inner_size([1240.0, 800.0])
            .with_min_inner_size([960.0, 640.0]),
        ..Default::default()
    };

    eframe::run_native(
        "RubikSolver",
        options,
        Box::new(|cc| Ok(Box::new(RubikApp::new(cc)))),
    )
}
