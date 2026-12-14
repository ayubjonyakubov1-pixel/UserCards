use eframe::egui;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use time::{Date, Month, OffsetDateTime};

#[cfg(target_os = "android")]
use android_activity::AndroidApp;

const BACKGROUND: egui::Color32 = egui::Color32::from_rgb(10, 16, 29);
const SURFACE: egui::Color32 = egui::Color32::from_rgb(17, 27, 44);
const INPUT: egui::Color32 = egui::Color32::from_rgb(24, 37, 57);
const INPUT_HOVER: egui::Color32 = egui::Color32::from_rgb(31, 47, 70);
const BORDER: egui::Color32 = egui::Color32::from_rgb(39, 55, 77);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(111, 231, 190);
const TEXT: egui::Color32 = egui::Color32::from_rgb(242, 246, 250);
const MUTED: egui::Color32 = egui::Color32::from_rgb(145, 161, 181);
const ERROR: egui::Color32 = egui::Color32::from_rgb(255, 133, 145);

#[cfg(target_os = "android")]
static PHOTO_PICKER_SENDER: std::sync::OnceLock<
    std::sync::Mutex<Option<std::sync::mpsc::Sender<PathBuf>>>,
> = std::sync::OnceLock::new();

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct UserForm {
    full_name: String,
    position: String,
    company: String,
    email: String,
    phone: String,
    birth_date: String,
    about: String,
    photo: Option<Vec<u8>>,
}

pub struct ProfileDatabase {
    connection: Connection,
}

impl ProfileDatabase {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| rusqlite::Error::ToSqlConversionFailure(Box::new(error)))?;
        }

        let connection = Connection::open(path)?;
        Self::initialize(&connection)?;
        Ok(Self { connection })
    }

    fn initialize(connection: &Connection) -> rusqlite::Result<()> {
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS profile (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                full_name TEXT NOT NULL,
                position TEXT NOT NULL,
                company TEXT NOT NULL,
                email TEXT NOT NULL,
                phone TEXT NOT NULL,
                birth_date TEXT NOT NULL,
                about TEXT NOT NULL,
                photo BLOB
            );",
        )?;
        Ok(())
    }

    fn load(&self) -> rusqlite::Result<Option<UserForm>> {
        self.connection
            .query_row(
                "SELECT full_name, position, company, email, phone, birth_date, about, photo
                 FROM profile WHERE id = 1",
                [],
                |row| {
                    Ok(UserForm {
                        full_name: row.get(0)?,
                        position: row.get(1)?,
                        company: row.get(2)?,
                        email: row.get(3)?,
                        phone: row.get(4)?,
                        birth_date: row.get(5)?,
                        about: row.get(6)?,
                        photo: row.get(7)?,
                    })
                },
            )
            .optional()
    }

    fn save(&self, form: &UserForm) -> rusqlite::Result<()> {
        self.connection.execute(
            "INSERT INTO profile
                (id, full_name, position, company, email, phone, birth_date, about, photo)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
                full_name = excluded.full_name,
                position = excluded.position,
                company = excluded.company,
                email = excluded.email,
                phone = excluded.phone,
                birth_date = excluded.birth_date,
                about = excluded.about,
                photo = excluded.photo",
            params![
                form.full_name,
                form.position,
                form.company,
                form.email,
                form.phone,
                form.birth_date,
                form.about,
                form.photo
            ],
        )?;
        Ok(())
    }

    fn clear(&self) -> rusqlite::Result<()> {
        self.connection
            .execute("DELETE FROM profile WHERE id = 1", [])?;
        Ok(())
    }
}

#[derive(Default, Deserialize, Serialize)]
pub struct UserCardsApp {
    form: UserForm,
    saved: bool,
    error: Option<String>,
    #[serde(skip)]
    database: Option<ProfileDatabase>,
    #[serde(skip)]
    photo_texture: Option<egui::TextureHandle>,
    #[serde(skip)]
    photo_receiver: Option<std::sync::mpsc::Receiver<PathBuf>>,
    #[cfg(target_os = "android")]
    #[serde(skip)]
    android_app: Option<AndroidApp>,
    #[cfg(target_os = "android")]
    #[serde(skip)]
    android_text_field: Option<FormTextField>,
    #[cfg(target_os = "android")]
    #[serde(skip)]
    android_ime_text: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FormTextField {
    FullName,
    Position,
    Company,
    Email,
    Phone,
    BirthDate,
    About,
}

impl UserCardsApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        database: rusqlite::Result<ProfileDatabase>,
    ) -> Self {
        cc.egui_ctx.set_theme(egui::ThemePreference::Dark);
        let mut style = (*cc.egui_ctx.style_of(egui::Theme::Dark)).clone();
        style.visuals = egui::Visuals::dark();
        style.visuals.panel_fill = BACKGROUND;
        style.visuals.window_fill = SURFACE;
        style.visuals.extreme_bg_color = INPUT;
        style.visuals.faint_bg_color = SURFACE;
        style.visuals.override_text_color = Some(TEXT);
        style.visuals.widgets.inactive.bg_fill = INPUT;
        style.visuals.widgets.hovered.bg_fill = INPUT_HOVER;
        style.visuals.widgets.active.bg_fill = INPUT_HOVER;
        style.visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, BORDER);
        style.visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, ACCENT);
        style.visuals.selection.bg_fill = ACCENT;
        style.visuals.selection.stroke = egui::Stroke::new(1.0, BACKGROUND);
        style.spacing.item_spacing = egui::vec2(0.0, 9.0);
        style.spacing.interact_size.y = 44.0;
        cc.egui_ctx.set_style_of(egui::Theme::Dark, style);

        let mut app: Self = cc
            .storage
            .and_then(|storage| eframe::get_value(storage, eframe::APP_KEY))
            .unwrap_or_default();

        match database {
            Ok(database) => {
                match database.load() {
                    Ok(Some(form)) => {
                        app.form = form;
                        app.saved = !app.form.full_name.trim().is_empty();
                    }
                    Ok(None) => {}
                    Err(error) => app.error = Some(format!("Ошибка чтения базы данных: {error}")),
                }
                app.database = Some(database);
            }
            Err(error) => {
                app.error = Some(format!("Не удалось открыть базу данных: {error}"));
            }
        }
        app
    }

    #[cfg(target_os = "android")]
    pub fn attach_android(
        &mut self,
        android_app: AndroidApp,
        photo_receiver: std::sync::mpsc::Receiver<PathBuf>,
    ) {
        self.android_app = Some(android_app);
        self.photo_receiver = Some(photo_receiver);
    }

    #[cfg(target_os = "android")]
    pub fn create_photo_picker_channel() -> std::sync::mpsc::Receiver<PathBuf> {
        let (sender, receiver) = std::sync::mpsc::channel();
        let slot = PHOTO_PICKER_SENDER.get_or_init(|| std::sync::Mutex::new(None));
        match slot.lock() {
            Ok(mut slot) => *slot = Some(sender),
            Err(error) => log::error!("Failed to initialize photo picker channel: {error}"),
        }
        receiver
    }

    #[cfg(target_os = "android")]
    pub fn send_photo_picker_result(path: PathBuf) {
        let Some(sender) = PHOTO_PICKER_SENDER.get() else {
            log::error!("Photo picker returned a photo before its channel was initialized");
            return;
        };
        let Ok(sender) = sender.lock() else {
            log::error!("Photo picker channel lock was poisoned");
            return;
        };
        if let Some(sender) = sender.as_ref() {
            if let Err(error) = sender.send(path) {
                log::error!("Failed to deliver the selected profile photo: {error}");
            }
        }
    }

    fn show_form(&mut self, ui: &mut egui::Ui) {
        let mut focused_text_field = None;
        let mut focused_text_changed = false;
        let completed = [
            &self.form.full_name,
            &self.form.position,
            &self.form.company,
            &self.form.email,
            &self.form.phone,
            &self.form.birth_date,
            &self.form.about,
        ]
        .iter()
        .filter(|value| !value.trim().is_empty())
        .count();

        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("ЗАПОЛНЕНИЕ")
                    .size(11.0)
                    .strong()
                    .color(MUTED),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!("{completed} из 7"))
                        .size(12.0)
                        .color(MUTED),
                );
            });
        });
        ui.add(
            egui::ProgressBar::new(completed as f32 / 7.0)
                .desired_height(6.0)
                .fill(ACCENT),
        );
        ui.add_space(14.0);

        egui::Frame::new()
            .fill(SURFACE)
            .stroke(egui::Stroke::new(1.0, BORDER))
            .corner_radius(egui::CornerRadius::same(18))
            .inner_margin(egui::Margin::same(18))
            .show(ui, |ui| {
                section_title(ui, "ОСНОВНОЕ");
                let response = text_field(
                    ui,
                    "Имя и фамилия *",
                    &mut self.form.full_name,
                    "Например, Анна Иванова",
                );
                track_text_field(
                    response,
                    FormTextField::FullName,
                    &mut focused_text_field,
                    &mut focused_text_changed,
                );
                let response = text_field(
                    ui,
                    "Должность",
                    &mut self.form.position,
                    "Например, дизайнер",
                );
                track_text_field(
                    response,
                    FormTextField::Position,
                    &mut focused_text_field,
                    &mut focused_text_changed,
                );
                let response =
                    text_field(ui, "Компания", &mut self.form.company, "Название компании");
                track_text_field(
                    response,
                    FormTextField::Company,
                    &mut focused_text_field,
                    &mut focused_text_changed,
                );

                ui.add_space(8.0);
                section_title(ui, "КОНТАКТЫ");
                let response = text_field(
                    ui,
                    "Электронная почта",
                    &mut self.form.email,
                    "name@example.com",
                );
                track_text_field(
                    response,
                    FormTextField::Email,
                    &mut focused_text_field,
                    &mut focused_text_changed,
                );
                let response = text_field(
                    ui,
                    "Телефон",
                    &mut self.form.phone,
                    "+код страны и номер, например +1 202 555 0123",
                );
                track_text_field(
                    response,
                    FormTextField::Phone,
                    &mut focused_text_field,
                    &mut focused_text_changed,
                );
                ui.label(
                    egui::RichText::new("Номер указывайте с кодом любой страны (+...).")
                        .size(11.0)
                        .color(MUTED),
                );
                ui.add_space(8.0);
                let response =
                    text_field(ui, "Дата рождения", &mut self.form.birth_date, "ДД.ММ.ГГГГ");
                track_text_field(
                    response,
                    FormTextField::BirthDate,
                    &mut focused_text_field,
                    &mut focused_text_changed,
                );

                ui.add_space(8.0);
                section_title(ui, "НЕСКОЛЬКО СЛОВ О СЕБЕ");
                let response = ui.add(
                    egui::TextEdit::multiline(&mut self.form.about)
                        .hint_text("Чем вы занимаетесь и чем можете быть полезны?")
                        .desired_rows(3)
                        .desired_width(ui.available_width()),
                );
                track_text_field(
                    response,
                    FormTextField::About,
                    &mut focused_text_field,
                    &mut focused_text_changed,
                );
                ui.add_space(10.0);
                section_title(ui, "ФОТО ПРОФИЛЯ");
                ui.horizontal(|ui| {
                    if ui.button("Выбрать фото").clicked() {
                        self.pick_profile_photo();
                    }
                    if self.form.photo.is_some() && ui.button("Убрать фото").clicked() {
                        self.form.photo = None;
                        self.photo_texture = None;
                    }
                });
            });

        ui.add_space(14.0);
        if let Some(error) = &self.error {
            ui.colored_label(ERROR, error);
            ui.add_space(6.0);
        }

        let button_width = ui.available_width();
        if ui
            .add_sized(
                [button_width, 50.0],
                egui::Button::new(
                    egui::RichText::new("СОЗДАТЬ ВИЗИТКУ")
                        .strong()
                        .color(BACKGROUND),
                )
                .fill(ACCENT)
                .corner_radius(egui::CornerRadius::same(13)),
            )
            .clicked()
        {
            if let Some(error) = validate_form(&self.form) {
                self.error = Some(error.to_owned());
            } else if let Some(database) = &self.database {
                match database.save(&self.form) {
                    Ok(()) => {
                        self.error = None;
                        self.saved = true;
                    }
                    Err(error) => {
                        self.error = Some(format!("Не удалось сохранить визитку: {error}"));
                    }
                }
            } else {
                self.error
                    .get_or_insert_with(|| "База данных недоступна.".to_owned());
            }
        }
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new("* Обязательное поле. Данные сохраняются только на устройстве.")
                .size(11.0)
                .color(MUTED),
        );
        ui.add_space(8.0);
        if ui
            .add_sized(
                [button_width, 44.0],
                egui::Button::new(egui::RichText::new("ОЧИСТИТЬ ФОРМУ").color(ERROR))
                    .fill(SURFACE)
                    .corner_radius(egui::CornerRadius::same(13)),
            )
            .clicked()
        {
            self.clear_profile();
        }
        self.sync_android_text_field(focused_text_field, focused_text_changed);
    }

    fn show_preview(&mut self, ui: &mut egui::Ui) {
        ui.label(
            egui::RichText::new("ГОТОВО")
                .size(11.0)
                .strong()
                .color(ACCENT),
        );
        ui.label(
            egui::RichText::new("Ваша визитка")
                .size(28.0)
                .strong()
                .color(TEXT),
        );
        ui.label(egui::RichText::new("Так вас увидят другие").color(MUTED));
        ui.add_space(16.0);

        egui::Frame::new()
            .fill(SURFACE)
            .stroke(egui::Stroke::new(1.0, BORDER))
            .corner_radius(egui::CornerRadius::same(20))
            .inner_margin(egui::Margin::same(20))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(texture) = &self.photo_texture {
                        ui.add(egui::Image::new(texture).fit_to_exact_size(egui::vec2(56.0, 56.0)));
                    } else {
                        egui::Frame::new()
                            .fill(ACCENT)
                            .corner_radius(egui::CornerRadius::same(28))
                            .inner_margin(egui::Margin::same(16))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(initials(&self.form.full_name))
                                        .size(18.0)
                                        .strong()
                                        .color(BACKGROUND),
                                );
                            });
                    }
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(&self.form.full_name)
                                .size(21.0)
                                .strong()
                                .color(TEXT),
                        );
                        let role =
                            match (self.form.position.is_empty(), self.form.company.is_empty()) {
                                (false, false) => {
                                    format!("{} · {}", self.form.position, self.form.company)
                                }
                                (false, true) => self.form.position.clone(),
                                (true, false) => self.form.company.clone(),
                                (true, true) => String::new(),
                            };
                        if !role.is_empty() {
                            ui.label(egui::RichText::new(role).color(MUTED));
                        }
                    });
                });

                if !self.form.about.is_empty() {
                    ui.add_space(18.0);
                    ui.label(&self.form.about);
                }

                if !self.form.birth_date.is_empty() {
                    ui.add_space(14.0);
                    contact_line(ui, "ДАТА РОЖДЕНИЯ", &self.form.birth_date);
                }
                if !self.form.email.is_empty() || !self.form.phone.is_empty() {
                    ui.add_space(18.0);
                    ui.separator();
                    if !self.form.email.is_empty() {
                        contact_line(ui, "EMAIL", &self.form.email);
                    }
                    if !self.form.phone.is_empty() {
                        contact_line(ui, "ТЕЛЕФОН", &self.form.phone);
                    }
                }
            });

        ui.add_space(18.0);
        let button_width = ui.available_width();
        if ui
            .add_sized(
                [button_width, 48.0],
                egui::Button::new(egui::RichText::new("ИЗМЕНИТЬ ДАННЫЕ").strong())
                    .fill(INPUT)
                    .corner_radius(egui::CornerRadius::same(13)),
            )
            .clicked()
        {
            self.saved = false;
        }
        ui.add_space(8.0);
        if ui
            .add_sized(
                [button_width, 44.0],
                egui::Button::new(egui::RichText::new("ОЧИСТИТЬ ВИЗИТКУ").color(ERROR))
                    .fill(SURFACE)
                    .corner_radius(egui::CornerRadius::same(13)),
            )
            .clicked()
        {
            self.clear_profile();
        }
    }

    fn clear_profile(&mut self) {
        match &self.database {
            Some(database) => match database.clear() {
                Ok(()) => {
                    self.form = UserForm::default();
                    self.saved = false;
                    self.error = None;
                    self.photo_texture = None;
                }
                Err(error) => {
                    self.error = Some(format!("Не удалось очистить визитку: {error}"));
                }
            },
            None => {
                self.error
                    .get_or_insert_with(|| "База данных недоступна.".to_owned());
            }
        }
    }

    fn pick_profile_photo(&mut self) {
        #[cfg(not(target_os = "android"))]
        {
            self.error = Some("Выбор фото доступен в Android-приложении.".to_owned());
        }
        #[cfg(target_os = "android")]
        if let Some(android_app) = self.android_app.clone() {
            android_app
                .clone()
                .run_on_java_main_thread(Box::new(move || {
                    let result = (|| {
                        let vm = unsafe { jni::JavaVM::from_raw(android_app.vm_as_ptr().cast()) };
                        vm.attach_current_thread(|env| {
                            use jni::objects::{Global, JObject};
                            let raw_activity = android_app.activity_as_ptr() as jni::sys::jobject;
                            let activity =
                                unsafe { env.as_cast_raw::<Global<JObject>>(&raw_activity)? };
                            env.call_method(
                                activity.as_ref(),
                                jni::jni_str!("pickProfilePhoto"),
                                jni::jni_sig!(() -> void),
                                &[],
                            )?;
                            Ok::<(), jni::errors::Error>(())
                        })
                    })();
                    if let Err(error) = result {
                        log::error!("Failed to launch the profile photo picker: {error}");
                    }
                }));
        }
    }

    fn receive_profile_photo(&mut self, ctx: &egui::Context) {
        let Some(receiver) = &self.photo_receiver else {
            return;
        };
        match receiver.try_recv() {
            Ok(path) => match std::fs::read(path) {
                Ok(bytes) => {
                    self.form.photo = Some(bytes);
                    self.photo_texture = None;
                    if let Some(database) = &self.database {
                        if let Err(error) = database.save(&self.form) {
                            self.error = Some(format!("Не удалось сохранить фото: {error}"));
                        }
                    }
                    ctx.request_repaint();
                }
                Err(error) => {
                    self.error = Some(format!("Не удалось прочитать фото: {error}"));
                }
            },
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.error = Some("Канал выбора фото был закрыт.".to_owned());
                self.photo_receiver = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }

    #[cfg(target_os = "android")]
    fn sync_android_ime_text(&mut self, ctx: &egui::Context) {
        let (Some(field), Some(android_app)) = (self.android_text_field, self.android_app.clone())
        else {
            return;
        };

        ctx.request_repaint_after(std::time::Duration::from_millis(50));
        let state = android_app.text_input_state();
        if self.android_ime_text.as_deref() != Some(state.text.as_str()) {
            self.set_form_text(field, state.text.clone());
            self.android_ime_text = Some(state.text);
            self.saved = false;
            self.error = None;
        }
    }

    fn sync_android_text_field(&mut self, field: Option<FormTextField>, changed: bool) {
        #[cfg(target_os = "android")]
        {
            self.android_text_field = field;
            let Some(field) = field else {
                self.android_ime_text = None;
                return;
            };
            let text = self.form_text(field).to_owned();
            if changed || self.android_ime_text.as_deref() != Some(text.as_str()) {
                if let Some(android_app) = &self.android_app {
                    use android_activity::input::{TextInputState, TextSpan};

                    let cursor = text.len();
                    android_app.set_text_input_state(TextInputState {
                        text: text.clone(),
                        selection: TextSpan {
                            start: cursor,
                            end: cursor,
                        },
                        compose_region: None,
                    });
                }
                self.android_ime_text = Some(text);
            }
        }
        #[cfg(not(target_os = "android"))]
        let _ = (field, changed);
    }

    #[cfg(target_os = "android")]
    fn form_text(&self, field: FormTextField) -> &str {
        match field {
            FormTextField::FullName => &self.form.full_name,
            FormTextField::Position => &self.form.position,
            FormTextField::Company => &self.form.company,
            FormTextField::Email => &self.form.email,
            FormTextField::Phone => &self.form.phone,
            FormTextField::BirthDate => &self.form.birth_date,
            FormTextField::About => &self.form.about,
        }
    }

    #[cfg(target_os = "android")]
    fn set_form_text(&mut self, field: FormTextField, text: String) {
        match field {
            FormTextField::FullName => self.form.full_name = text,
            FormTextField::Position => self.form.position = text,
            FormTextField::Company => self.form.company = text,
            FormTextField::Email => self.form.email = text,
            FormTextField::Phone => self.form.phone = text,
            FormTextField::BirthDate => self.form.birth_date = text,
            FormTextField::About => self.form.about = text,
        }
    }
}

impl eframe::App for UserCardsApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        #[cfg(target_os = "android")]
        self.sync_android_ime_text(ui.ctx());
        self.receive_profile_photo(ui.ctx());
        if self.photo_texture.is_none() {
            if let Some(bytes) = &self.form.photo {
                match image::load_from_memory(bytes) {
                    Ok(image) => {
                        let rgba = image.to_rgba8();
                        let size = [rgba.width() as usize, rgba.height() as usize];
                        let color_image =
                            egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                        self.photo_texture = Some(ui.ctx().load_texture(
                            "profile-photo",
                            color_image,
                            egui::TextureOptions::LINEAR,
                        ));
                    }
                    Err(error) => {
                        self.error = Some(format!("Не удалось загрузить фото профиля: {error}"));
                        self.form.photo = None;
                    }
                }
            }
        }
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin {
                        left: 20,
                        right: 20,
                        top: 24,
                        bottom: 24,
                    })
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            egui::Frame::new()
                                .fill(ACCENT)
                                .corner_radius(egui::CornerRadius::same(9))
                                .inner_margin(egui::Margin::same(8))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new("UC")
                                            .size(13.0)
                                            .strong()
                                            .color(BACKGROUND),
                                    );
                                });
                            ui.vertical(|ui| {
                                ui.label(egui::RichText::new("USERCARDS").strong().color(TEXT));
                                ui.label(
                                    egui::RichText::new("ВАША ЦИФРОВАЯ ВИЗИТКА")
                                        .size(9.0)
                                        .color(MUTED),
                                );
                            });
                        });
                        ui.add_space(26.0);

                        if self.saved {
                            self.sync_android_text_field(None, false);
                            self.show_preview(ui);
                        } else {
                            ui.label(
                                egui::RichText::new("Создайте свою\nвизитку")
                                    .size(30.0)
                                    .strong()
                                    .color(TEXT),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                egui::RichText::new(
                                    "Представьтесь красиво — всё важное в одном месте.",
                                )
                                .color(MUTED),
                            );
                            ui.add_space(20.0);
                            self.show_form(ui);
                        }
                    });
            });
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }
}

fn section_title(ui: &mut egui::Ui, title: &str) {
    ui.label(egui::RichText::new(title).size(11.0).strong().color(ACCENT));
    ui.add_space(3.0);
}

fn text_field(ui: &mut egui::Ui, label: &str, value: &mut String, hint: &str) -> egui::Response {
    ui.label(egui::RichText::new(label).size(12.0).color(MUTED));
    let response = ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .font(egui::FontId::proportional(15.0))
            .desired_width(ui.available_width()),
    );
    ui.add_space(7.0);
    response
}

fn track_text_field(
    response: egui::Response,
    field: FormTextField,
    focused_field: &mut Option<FormTextField>,
    changed: &mut bool,
) {
    if response.has_focus() {
        *focused_field = Some(field);
        *changed = response.changed();
    }
}

fn contact_line(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(label).size(10.0).strong().color(MUTED));
        ui.add_space(8.0);
        ui.label(egui::RichText::new(value).color(TEXT));
    });
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|part| part.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

fn validate_form(form: &UserForm) -> Option<&'static str> {
    if form.full_name.trim().is_empty() {
        return Some("Укажите имя и фамилию.");
    }

    let email = form.email.trim();
    if !email.is_empty() {
        let Some((name, domain)) = email.split_once('@') else {
            return Some("Проверьте адрес электронной почты.");
        };
        if name.is_empty() || domain.is_empty() || domain.contains(char::is_whitespace) {
            return Some("Проверьте адрес электронной почты.");
        }
    }

    let phone = form.phone.trim();
    if !phone.is_empty() {
        if !phone.starts_with('+') {
            return Some("Добавьте международный код страны, начиная с +.");
        }
        let Ok(number) = phonenumber::parse(None, phone) else {
            return Some("Проверьте номер и международный код страны.");
        };
        if !phonenumber::is_valid(&number) {
            return Some("Проверьте номер и международный код страны.");
        }
    }

    if !form.birth_date.trim().is_empty() && parse_birth_date(&form.birth_date).is_none() {
        return Some("Введите дату рождения в формате ДД.ММ.ГГГГ.");
    }

    None
}

fn parse_birth_date(value: &str) -> Option<Date> {
    let mut parts = value.trim().split('.');
    let day = parts.next()?.parse::<u8>().ok()?;
    let month = parts.next()?.parse::<u8>().ok()?;
    let year = parts.next()?.parse::<i32>().ok()?;
    if parts.next().is_some() || year.to_string().len() != 4 {
        return None;
    }
    let month = Month::try_from(month).ok()?;
    let date = Date::from_calendar_date(year, month, day).ok()?;
    (date <= OffsetDateTime::now_utc().date()).then_some(date)
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_ayubjonyakubov1_usercards_UserCardsActivity_nativeOnPhotoSelected(
    mut env: jni::EnvUnowned,
    _class: jni::objects::JClass,
    path: jni::objects::JString,
) {
    env.with_env(|env| {
        let path = path.mutf8_chars(env)?.to_str().into_owned();
        UserCardsApp::send_photo_picker_result(PathBuf::from(path));
        Ok::<(), jni::errors::Error>(())
    })
    .resolve::<jni::errors::LogErrorAndDefault>();
}

#[cfg(test)]
mod tests {
    use super::{parse_birth_date, validate_form, ProfileDatabase, UserForm};
    use rusqlite::Connection;

    #[test]
    fn requires_a_name() {
        assert_eq!(
            validate_form(&UserForm::default()),
            Some("Укажите имя и фамилию.")
        );
    }

    #[test]
    fn accepts_optional_email() {
        let form = UserForm {
            full_name: "Анна Иванова".to_owned(),
            ..UserForm::default()
        };
        assert_eq!(validate_form(&form), None);
    }

    #[test]
    fn rejects_malformed_email() {
        let form = UserForm {
            full_name: "Анна Иванова".to_owned(),
            email: "not-an-email".to_owned(),
            ..UserForm::default()
        };
        assert_eq!(
            validate_form(&form),
            Some("Проверьте адрес электронной почты.")
        );
    }

    #[test]
    fn accepts_international_numbers() {
        for phone in ["+12025550123", "+447911123456", "+998901234567"] {
            let form = UserForm {
                full_name: "Анна Иванова".to_owned(),
                phone: phone.to_owned(),
                ..UserForm::default()
            };
            assert_eq!(validate_form(&form), None, "phone {phone}");
        }
    }

    #[test]
    fn requires_a_country_code_for_phone_numbers() {
        let form = UserForm {
            full_name: "Анна Иванова".to_owned(),
            phone: "901234567".to_owned(),
            ..UserForm::default()
        };
        assert_eq!(
            validate_form(&form),
            Some("Добавьте международный код страны, начиная с +.")
        );
    }

    #[test]
    fn validates_optional_birth_dates() {
        assert!(parse_birth_date("29.02.2000").is_some());
        assert!(parse_birth_date("29.02.2001").is_none());
        assert!(parse_birth_date("31.04.2000").is_none());
        assert!(parse_birth_date("01.01.3000").is_none());
    }

    #[test]
    fn saves_loads_and_clears_profile_in_sqlite() {
        let database = ProfileDatabase {
            connection: Connection::open_in_memory().expect("open in-memory database"),
        };
        ProfileDatabase::initialize(&database.connection).expect("initialize database");
        let form = UserForm {
            full_name: "Анна Иванова".to_owned(),
            phone: "+12025550123".to_owned(),
            birth_date: "29.02.2000".to_owned(),
            photo: Some(vec![1, 2, 3]),
            ..UserForm::default()
        };

        database.save(&form).expect("save profile");
        let loaded = database
            .load()
            .expect("load profile")
            .expect("profile exists");
        assert_eq!(loaded.full_name, form.full_name);
        assert_eq!(loaded.phone, form.phone);
        assert_eq!(loaded.birth_date, form.birth_date);
        assert_eq!(loaded.photo, form.photo);

        database.clear().expect("clear profile");
        assert!(database.load().expect("load cleared profile").is_none());
    }
}
