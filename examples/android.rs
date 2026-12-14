use android_activity::AndroidApp;
use eframe::egui;
use usercards::UserCardsApp;

#[no_mangle]
fn android_main(android_app: AndroidApp) {
    let options = eframe::NativeOptions {
        android_app: Some(android_app),
        ..Default::default()
    };

    eframe::run_native(
        "UserCards",
        options,
        Box::new(|cc| Ok(Box::new(UserCardsApp::new(cc)))),
    )
    .expect("failed to start UserCards");
}
