use eframe::egui;
use serde::{Deserialize, Serialize};

const BACKGROUND: egui::Color32 = egui::Color32::from_rgb(10, 16, 29);
const SURFACE: egui::Color32 = egui::Color32::from_rgb(17, 27, 44);
const INPUT: egui::Color32 = egui::Color32::from_rgb(24, 37, 57);
const INPUT_HOVER: egui::Color32 = egui::Color32::from_rgb(31, 47, 70);
const BORDER: egui::Color32 = egui::Color32::from_rgb(39, 55, 77);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(111, 231, 190);
const TEXT: egui::Color32 = egui::Color32::from_rgb(242, 246, 250);
const MUTED: egui::Color32 = egui::Color32::from_rgb(145, 161, 181);
const ERROR: egui::Color32 = egui::Color32::from_rgb(255, 133, 145);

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

        cc.storage
            .and_then(|storage| eframe::get_value(storage, eframe::APP_KEY))
            .unwrap_or_default()
    }

    fn show_form(&mut self, ui: &mut egui::Ui) {
        let completed = [
            &self.form.full_name,
            &self.form.position,
            &self.form.company,
            &self.form.email,
            &self.form.phone,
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
                    egui::RichText::new(format!("{completed} из 6"))
                        .size(12.0)
                        .color(MUTED),
                );
            });
        });
        ui.add(
            egui::ProgressBar::new(completed as f32 / 6.0)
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

                ui.add_space(8.0);
                section_title(ui, "КОНТАКТЫ");
                text_field(
                    ui,
                    "Электронная почта",
                    &mut self.form.email,
                    "name@example.com",
                );
                text_field(ui, "Телефон", &mut self.form.phone, "+7 900 000-00-00");

                ui.add_space(8.0);
                section_title(ui, "НЕСКОЛЬКО СЛОВ О СЕБЕ");
                ui.add(
                    egui::TextEdit::multiline(&mut self.form.about)
                        .hint_text("Чем вы занимаетесь и чем можете быть полезны?")
                        .desired_rows(3)
                        .desired_width(ui.available_width()),
                );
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
            } else {
                self.error = None;
                self.saved = true;
            }
        }
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new("* Обязательное поле. Данные сохраняются только на устройстве.")
                .size(11.0)
                .color(MUTED),
        );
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
                    egui::Frame::new()
                        .fill(ACCENT)
                        .corner_radius(egui::CornerRadius::same(24))
                        .inner_margin(egui::Margin::same(13))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(initials(&self.form.full_name))
                                    .size(18.0)
                                    .strong()
                                    .color(BACKGROUND),
                            );
                        });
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
    }
}

impl eframe::App for UserCardsApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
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

fn text_field(ui: &mut egui::Ui, label: &str, value: &mut String, hint: &str) {
    ui.label(egui::RichText::new(label).size(12.0).color(MUTED));
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .font(egui::FontId::proportional(15.0))
            .desired_width(ui.available_width()),
    );
    ui.add_space(7.0);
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
