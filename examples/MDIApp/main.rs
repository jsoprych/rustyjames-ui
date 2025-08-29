use eframe::egui;
use rustyjames_ui::app::mdi::MdiApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Rustyjames UI MDI Example",
        options,
        Box::new(|cc| Ok(Box::new(MdiApp::new(cc)))),
    )
}