use crate::log_window::{self, Step};
use adw::prelude::*;
use gtk;
use parch_core::fonts::{self, get_category_label, FontCategory, FONT_PACKAGES};

pub fn build_page(toast_overlay: &adw::ToastOverlay) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();

    let intro = adw::PreferencesGroup::builder()
        .title("Fonts")
        .description("Install fonts from the configured repositories.")
        .build();
    page.add(&intro);

    let categories: Vec<FontCategory> =
        vec![FontCategory::Ui, FontCategory::Mono, FontCategory::Nerd];

    for category in &categories {
        let group = adw::PreferencesGroup::builder()
            .title(get_category_label(category))
            .build();

        for font in FONT_PACKAGES {
            if &font.category != category {
                continue;
            }

            let row = adw::ActionRow::builder()
                .title(font.name)
                .subtitle(font.description)
                .activatable(false)
                .build();

            if fonts::is_installed(font.package) {
                let check = gtk::Image::from_icon_name("object-select-symbolic");
                check.add_css_class("success");
                row.add_suffix(&check);
            } else {
                let install_btn = gtk::Button::builder()
                    .label("Install")
                    .valign(gtk::Align::Center)
                    .css_classes(["suggested-action"])
                    .build();

                row.add_suffix(&install_btn);

                let btn_ref = install_btn.clone();
                let row_ref = row.clone();
                let toast_clone = toast_overlay.clone();
                let font_package = font.package.to_string();
                let font_name = font.name.to_string();

                install_btn.connect_clicked(move |_| {
                    let Some(parent) = btn_ref.root().and_downcast::<gtk::Window>() else {
                        return;
                    };

                    let toast = toast_clone.clone();
                    let name_clone = font_name.clone();
                    let row_clone = row_ref.clone();
                    let btn_clone = btn_ref.clone();

                    log_window::run(
                        &format!("Installing {font_name}"),
                        &parent,
                        vec![Step::Run {
                            program: "pkexec".into(),
                            args: vec![
                                "pacman".into(),
                                "-S".into(),
                                "--needed".into(),
                                "--noconfirm".into(),
                                font_package.clone(),
                            ],
                        }],
                        Vec::new(),
                        move |ok| {
                            if ok {
                                btn_clone.set_visible(false);
                                let check = gtk::Image::from_icon_name("object-select-symbolic");
                                check.add_css_class("success");
                                row_clone.add_suffix(&check);
                                toast
                                    .add_toast(adw::Toast::new(&format!("Installed {name_clone}")));
                            } else {
                                toast.add_toast(adw::Toast::new(&format!(
                                    "Could not install {name_clone}, see the log"
                                )));
                            }
                        },
                    );
                });
            }

            group.add(&row);
        }

        page.add(&group);
    }

    page
}
