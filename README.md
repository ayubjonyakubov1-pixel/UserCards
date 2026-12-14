# UserCards

Небольшое Android-приложение на Rust для создания цифровой визитки. В форме можно указать имя, должность, компанию, почту, международный номер, дату рождения, описание и фото профиля. Данные и фото сохраняются локально в SQLite на устройстве. Android-версия использует GameActivity для экранной клавиатуры и ввода на русском языке.

## Запуск на компьютере

```sh
cargo run
```

## Сборка APK вручную

Нужны Rust, Android SDK/NDK, Gradle 8.11.1 и `cargo-ndk`:

```sh
rustup target add aarch64-linux-android
cargo install cargo-ndk
cargo ndk -t arm64-v8a -- build --release --example android
mkdir -p android/app/src/main/jniLibs/arm64-v8a
cp target/aarch64-linux-android/release/examples/libandroid.so \
  android/app/src/main/jniLibs/arm64-v8a/libusercards.so
gradle -p android assembleDebug
```

Debug APK появится в `android/app/build/outputs/apk/debug/app-debug.apk`. APK также автоматически собирается GitHub Actions при push, открытии pull request и ручном запуске workflow; файл находится в артефактах запуска под именем `usercards-apk`.
