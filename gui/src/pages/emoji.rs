use crate::confirm;
use crate::log_window::{self, Step};
use adw::prelude::*;
use gtk;
use parch_core::emoji;
use std::cell::RefCell;
use std::rc::Rc;

pub fn build_page(toast_overlay: &adw::ToastOverlay) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();

    let group = adw::PreferencesGroup::builder()
        .title("Emoji set")
        .description("Choose the emoji set used by Parch Linux.")
        .build();

    let current = emoji::get_installed_emoji();
    let current_row = adw::ActionRow::builder()
        .title("Installed")
        .subtitle(emoji::installed_name().unwrap_or("None"))
        .activatable(false)
        .build();
    group.add(&current_row);

    let selected_ref = Rc::new(RefCell::new(current.clone()));
    let mut first_radio: Option<gtk::CheckButton> = None;

    for emoji_set in emoji::EMOJI_SETS {
        let row = adw::ActionRow::builder()
            .title(emoji_set.name)
            .subtitle(emoji_set.description)
            .activatable(true)
            .build();

        let radio = gtk::CheckButton::builder()
            .active(current.as_deref() == Some(emoji_set.package))
            .valign(gtk::Align::Center)
            .build();

        if let Some(first) = &first_radio {
            radio.set_group(Some(first));
        } else {
            first_radio = Some(radio.clone());
        }

        row.add_suffix(&radio);

        let package = emoji_set.package.to_string();
        let selected = selected_ref.clone();
        radio.connect_toggled(move |button| {
            if button.is_active() {
                *selected.borrow_mut() = Some(package.clone());
            }
        });

        let radio_ref = radio.clone();
        row.connect_activated(move |_| {
            radio_ref.set_active(true);
        });

        group.add(&row);
    }

    let apply_row = adw::ActionRow::builder()
        .title("Apply selection")
        .activatable(false)
        .build();
    let apply_btn = gtk::Button::builder()
        .label("Apply")
        .valign(gtk::Align::Center)
        .css_classes(["suggested-action"])
        .build();
    apply_row.add_suffix(&apply_btn);
    group.add(&apply_row);
    page.add(&group);

    let btn_ref = apply_btn.clone();
    let toast_clone = toast_overlay.clone();
    let current_row_clone = current_row.clone();

    apply_btn.connect_clicked(move |_| {
        let Some(parent) = btn_ref.root().and_downcast::<gtk::Window>() else {
            return;
        };
        let Some(package) = selected_ref.borrow().clone() else {
            toast_clone.add_toast(adw::Toast::new("Choose an emoji set first"));
            return;
        };

        let old = emoji::get_installed_emoji();
        if old.as_deref() == Some(package.as_str()) {
            toast_clone.add_toast(adw::Toast::new("That emoji set is already installed"));
            return;
        }

        let mut steps = Vec::new();
        if let Some(ref old_package) = old {
            steps.push(Step::Run {
                program: "pkexec".into(),
                args: vec![
                    "pacman".into(),
                    "-R".into(),
                    "--noconfirm".into(),
                    old_package.clone(),
                ],
            });
        }
        steps.push(Step::Run {
            program: "pkexec".into(),
            args: vec![
                "pacman".into(),
                "-S".into(),
                "--needed".into(),
                "--noconfirm".into(),
                package.clone(),
            ],
        });

        let mut rollback = Vec::new();
        if let Some(ref old_package) = old {
            rollback.push(Step::Run {
                program: "pkexec".into(),
                args: vec![
                    "pacman".into(),
                    "-S".into(),
                    "--needed".into(),
                    "--noconfirm".into(),
                    old_package.clone(),
                ],
            });
        }

        let toast = toast_clone.clone();
        let current_row = current_row_clone.clone();
        let display = emoji::EMOJI_SETS
            .iter()
            .find(|set| set.package == package.as_str())
            .map(|set| set.name)
            .unwrap_or(package.as_str())
            .to_string();

        let action_parent = parent.clone();
        let action = move || {
            let toast = toast.clone();
            let current_row = current_row.clone();
            let display = display.clone();
            log_window::run(
                "Changing emoji set",
                &action_parent,
                steps.clone(),
                rollback.clone(),
                move |ok| {
                    if ok {
                        toast.add_toast(adw::Toast::new(&format!(
                            "Installed the {display} emoji set"
                        )));
                        current_row.set_subtitle(&display);
                    } else {
                        toast.add_toast(adw::Toast::new("Emoji change failed, see the log"));
                    }
                },
            );
        };

        if old.is_some() {
            confirm::confirm(
                &parent,
                "Change emoji set?",
                "The current emoji set is removed first. If the new set fails to install, the previous one is restored.",
                action,
            );
        } else {
            action();
        }
    });

    page
}
