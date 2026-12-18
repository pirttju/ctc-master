mod app;
mod views;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Rail CTC — Signalling & Dispatch")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([800.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Rail CTC",
        options,
        Box::new(|cc| Ok(Box::new(app::CtcApp::new(cc)))),
    )
}