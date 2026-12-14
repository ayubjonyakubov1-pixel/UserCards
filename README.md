# UserCards

Небольшое Android-приложение на Rust для создания цифровой визитки. Заполните имя, должность, компанию, почту, телефон и короткое описание, затем сохраните данные и посмотрите предпросмотр. Имя обязательно; адрес почты проверяется, если он указан. Данные хранятся локально на устройстве.

## Запуск на компьютере

```sh
cargo run
```

## Сборка APK вручную

Нужны Rust, Android SDK/NDK и `cargo-apk`:

```sh
rustup target add aarch64-linux-android
cargo install cargo-apk
cargo apk build --example android
```

Команда создаёт debug-подписанный APK для установки на устройство. Для release-сборки нужен собственный signing keystore. APK также автоматически собирается GitHub Actions при push, открытии pull request и ручном запуске workflow. Готовый файл доступен в артефактах запуска workflow под именем `usercards-apk`.
