mod app;
mod ui;

use app::App;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 700.0])
            .with_title("Ferrite"),
        ..Default::default()
    };

    eframe::run_native(
        "Ferrite",
        options,
        Box::new(|_cc| Ok(Box::new(App::default()))),
    )
}