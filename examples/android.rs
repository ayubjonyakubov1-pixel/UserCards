#[cfg(target_os = "android")]
use android_activity::AndroidApp;
#[cfg(target_os = "android")]
use usercards::UserCardsApp;

#[cfg(target_os = "android")]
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
