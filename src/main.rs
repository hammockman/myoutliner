mod controller;
mod db;
mod export;
mod gui;
mod model;

use gui::app::MyOutlinerApp;
use gui::icon::create_app_icon;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([900.0, 700.0])
            .with_title("MyOutliner")
            .with_icon(create_app_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "MyOutliner",
        native_options,
        Box::new(|cc| Ok(Box::new(MyOutlinerApp::new(cc)))),
    )
}
