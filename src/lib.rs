use eframe::egui;
use serde::{Deserialize, Serialize};

#[derive(Default, Deserialize, Serialize)]
struct UserForm {
    full_name: String,
    position: String,
    company: String,
    email: String,
    phone: String,
    about: String,
}

#[derive(Default, Deserialize, Serialize)]
pub struct UserCardsApp {
    form: UserForm,
    saved: bool,
    error: Option<String>,
}

impl UserCardsApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::light());
        eframe::get_value(cc.storage, eframe::APP_KEY).unwrap_or_default()
    }

    fn show_form(&mut self, ui: &mut egui::Ui) {
        ui.label("Заполните данные, чтобы создать цифровую визитку.");
        ui.add_space(12.0);

        text_field(
            ui,
            "Имя и фамилия *",
            &mut self.form.full_name,
            "Например, Анна Иванова",
        );
        text_field(
            ui,
            "Должность",
            &mut self.form.position,
            "Например, дизайнер",
        );
        text_field(ui, "Компания", &mut self.form.company, "Название компании");
        text_field(
            ui,
            "Электронная почта",
            &mut self.form.email,
            "name@example.com",
        );
        text_field(ui, "Телефон", &mut self.form.phone, "+7 900 000-00-00");

        ui.label(egui::RichText::new("О себе").strong());
        ui.add(
            egui::TextEdit::multiline(&mut self.form.about)
                .hint_text("Коротко расскажите о себе")
                .desired_rows(3)
                .desired_width(ui.available_width()),
        );

        ui.add_space(16.0);
        if let Some(error) = &self.error {
            ui.colored_label(egui::Color32::DARK_RED, error);
            ui.add_space(8.0);
        }

        let button_width = ui.available_width();
        if ui
            .add_sized([button_width, 44.0], egui::Button::new("Сохранить визитку"))
            .clicked()
        {
            if let Some(error) = validate_form(&self.form) {
                self.error = Some(error.to_owned());
            } else {
                self.error = None;
                self.saved = true;
            }
        }
    }

    fn show_preview(&mut self, ui: &mut egui::Ui) {
        ui.label("Предпросмотр вашей визитки");
        ui.add_space(12.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.heading(&self.form.full_name);

            let role = match (self.form.position.is_empty(), self.form.company.is_empty()) {
                (false, false) => format!("{} · {}", self.form.position, self.form.company),
                (false, true) => self.form.position.clone(),
                (true, false) => self.form.company.clone(),
                (true, true) => String::new(),
            };
            if !role.is_empty() {
                ui.label(role);
            }

            if !self.form.email.is_empty() {
                ui.label(format!("✉  {}", self.form.email));
            }
            if !self.form.phone.is_empty() {
                ui.label(format!("☎  {}", self.form.phone));
            }
            if !self.form.about.is_empty() {
                ui.separator();
                ui.label(&self.form.about);
            }
        });

        ui.add_space(16.0);
        let button_width = ui.available_width();
        if ui
            .add_sized([button_width, 44.0], egui::Button::new("Изменить данные"))
            .clicked()
        {
            self.saved = false;
        }
    }
}

impl eframe::App for UserCardsApp {
    fn ui(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(12.0);
                    ui.heading("UserCards");
                    ui.add_space(8.0);

                    if self.saved {
                        self.show_preview(ui);
                    } else {
                        self.show_form(ui);
                    }
                });
        });
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }
}

fn text_field(ui: &mut egui::Ui, label: &str, value: &mut String, hint: &str) {
    ui.label(egui::RichText::new(label).strong());
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .desired_width(ui.available_width()),
    );
    ui.add_space(8.0);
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

    None
}

#[cfg(test)]
mod tests {
    use super::{validate_form, UserForm};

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
}
