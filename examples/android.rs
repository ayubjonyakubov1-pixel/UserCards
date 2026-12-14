#[cfg(target_os = "android")]
use android_activity::AndroidApp;
#[cfg(target_os = "android")]
use usercards::{ProfileDatabase, UserCardsApp};

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(android_app: AndroidApp) {
    let database = android_app
        .internal_data_path()
        .map(|path| ProfileDatabase::open(&path.join("usercards.sqlite")))
        .unwrap_or_else(|| {
            Err(rusqlite::Error::InvalidPath(std::path::PathBuf::from(
                "Android internal data directory",
            )))
        });
    let photo_receiver = UserCardsApp::create_photo_picker_channel();
    let options = eframe::NativeOptions {
        android_app: Some(android_app.clone()),
        ..Default::default()
    };

    eframe::run_native(
        "UserCards",
        options,
        Box::new(move |cc| {
            let mut app = UserCardsApp::new(cc, database);
            app.attach_android(android_app, photo_receiver);
            Ok(Box::new(app))
        }),
    )
    .expect("failed to start UserCards");
}

#[cfg(target_os = "android")]
use rusqlite;
