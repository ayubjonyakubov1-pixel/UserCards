use eframe::egui;
use usercards::UserCardsApp;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([390.0, 780.0])
            .with_min_inner_size([320.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "UserCards",
        options,
        Box::new(|cc| Ok(Box::new(UserCardsApp::new(cc)))),
    )
}
