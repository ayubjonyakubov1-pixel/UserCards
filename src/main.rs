use eframe::egui;
use std::path::PathBuf;
use usercards::{ProfileDatabase, UserCardsApp};

fn database_path() -> PathBuf {
    let data_dir = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .map(|home| home.join(".local").join("share"))
        })
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    data_dir.join("usercards").join("usercards.sqlite")
}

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
        Box::new(|cc| {
            Ok(Box::new(UserCardsApp::new(
                cc,
                ProfileDatabase::open(&database_path()),
            )))
        }),
    )
}
