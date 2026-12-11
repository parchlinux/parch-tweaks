use crate::confirm;
use crate::log_window::{self, Step};
use adw::prelude::*;
use gtk;
use parch_core::aur;

pub fn build_page(toast_overlay: &adw::ToastOverlay) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();

    let group = adw::PreferencesGroup::builder()
        .title("AUR helpers")
        .description("Install an AUR helper. Existing helpers are kept.")
        .build();

    let current_row = adw::ActionRow::builder()
        .title("Installed")
        .subtitle(installed_text())
        .activatable(false)
        .build();
    group.add(&current_row);

    for helper in aur::AUR_HELPERS {
        let row = adw::ActionRow::builder()
            .title(helper.name)
            .subtitle(if helper.is_default {
                "Default for Parch Linux"
            } else {
                ""
            })
            .activatable(false)
            .build();

        let installed_helper = aur::installed_helpers().contains(&helper.name);

        if installed_helper {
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
            let current_row_clone = current_row.clone();
            let name = helper.name.to_string();
            let package = helper.package.to_string();

            install_btn.connect_clicked(move |_| {
                let Some(parent) = btn_ref.root().and_downcast::<gtk::Window>() else {
                    return;
                };
                let toast = toast_clone.clone();
                let current_row = current_row_clone.clone();
                let name = name.clone();
                let package = package.clone();
                let row = row_ref.clone();
                let button = btn_ref.clone();
                let action_parent = parent.clone();

                confirm::confirm(
                    &parent,
                    &format!("Install {name}?"),
                    "The package is installed from the configured repositories.",
                    move || {
                        let toast = toast.clone();
                        let current_row = current_row.clone();
                        let name = name.clone();
                        let row = row.clone();
                        let button = button.clone();
                        log_window::run(
                            &format!("Installing {name}"),
                            &action_parent,
                            vec![Step::Run {
                                program: "pkexec".into(),
                                args: vec![
                                    "pacman".into(),
                                    "-S".into(),
                                    "--needed".into(),
                                    "--noconfirm".into(),
                                    package.clone(),
                                ],
                            }],
                            Vec::new(),
                            move |ok| {
                                if ok {
                                    button.set_visible(false);
                                    let check =
                                        gtk::Image::from_icon_name("object-select-symbolic");
                                    check.add_css_class("success");
                                    row.add_suffix(&check);
                                    current_row.set_subtitle(&installed_text());
                                    toast.add_toast(adw::Toast::new(&format!("Installed {name}")));
                                } else {
                                    toast.add_toast(adw::Toast::new(&format!(
                                        "Could not install {name}, see the log"
                                    )));
                                }
                            },
                        );
                    },
                );
            });
        }

        group.add(&row);
    }

    page.add(&group);
    page
}

fn installed_text() -> String {
    let helpers = aur::installed_helpers();
    if helpers.is_empty() {
        "None".to_string()
    } else {
        helpers.join(", ")
    }
}
