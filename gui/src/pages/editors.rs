use crate::confirm;
use crate::log_window::{self, Step};
use adw::prelude::*;
use gtk;
use parch_core::{editor, state};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

struct RowHandles {
    name: String,
    button: gtk::Button,
    check: gtk::Image,
}

pub fn build_page(toast_overlay: &adw::ToastOverlay) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();

    let intro = adw::PreferencesGroup::builder()
        .title("Editor configurations")
        .description(
            "Install a pre-configured editor setup. An existing config is backed up first.",
        )
        .build();
    let detected = adw::ActionRow::builder()
        .title("Detected editor")
        .subtitle(editor::get_installed_editor().unwrap_or_else(|| "None".to_string()))
        .activatable(false)
        .build();
    intro.add(&detected);
    page.add(&intro);

    let neovim_group = adw::PreferencesGroup::builder().title("Neovim").build();
    let neovim_configs: Vec<(&'static str, &'static str, &'static str)> = editor::NEOVIM_CONFIGS
        .iter()
        .map(|config| (config.name, config.repo, config.note))
        .collect();
    add_rows(
        &neovim_group,
        "neovim",
        neovim_configs,
        |_| editor::neovim_target(),
        "nvim",
        toast_overlay,
    );
    page.add(&neovim_group);

    let emacs_group = adw::PreferencesGroup::builder().title("Emacs").build();
    let emacs_configs: Vec<(&'static str, &'static str, &'static str)> = editor::EMACS_CONFIGS
        .iter()
        .map(|config| (config.name, config.repo, config.note))
        .collect();
    add_rows(
        &emacs_group,
        "emacs",
        emacs_configs,
        |name| editor::emacs_target(name),
        "emacs",
        toast_overlay,
    );
    page.add(&emacs_group);

    let backup_group = adw::PreferencesGroup::builder().title("Backups").build();
    let backups = adw::ActionRow::builder()
        .title("Saved to")
        .subtitle(state::backups_dir().display().to_string())
        .activatable(false)
        .build();
    backup_group.add(&backups);
    page.add(&backup_group);

    page
}

fn add_rows<F>(
    group: &adw::PreferencesGroup,
    category: &'static str,
    configs: Vec<(&'static str, &'static str, &'static str)>,
    target_for: F,
    binary: &'static str,
    toast_overlay: &adw::ToastOverlay,
) where
    F: Fn(&str) -> PathBuf + Clone + 'static,
{
    let installed = editor::get_installed_config(category);
    let rows: Rc<RefCell<Vec<RowHandles>>> = Rc::new(RefCell::new(Vec::new()));

    for (name, repo, note) in configs {
        let row = adw::ActionRow::builder()
            .title(name)
            .subtitle(if note.is_empty() {
                repo.to_string()
            } else {
                format!("{repo} - {note}")
            })
            .activatable(false)
            .build();

        let suffix = gtk::Box::new(gtk::Orientation::Horizontal, 6);

        let check = gtk::Image::from_icon_name("object-select-symbolic");
        check.add_css_class("success");
        check.set_visible(installed.as_deref() == Some(name));

        let button = gtk::Button::builder()
            .label("Install")
            .valign(gtk::Align::Center)
            .css_classes(["suggested-action"])
            .build();
        button.set_visible(installed.as_deref() != Some(name));

        suffix.append(&button);
        suffix.append(&check);
        row.add_suffix(&suffix);
        group.add(&row);

        rows.borrow_mut().push(RowHandles {
            name: name.to_string(),
            button: button.clone(),
            check,
        });

        let toast_clone = toast_overlay.clone();
        let rows_clone = rows.clone();
        let repo = repo.to_string();
        let name = name.to_string();
        let target_for = target_for.clone();

        let button_handle = button.clone();
        button.connect_clicked(move |_| {
            let Some(parent) = button_handle.root().and_downcast::<gtk::Window>() else {
                return;
            };

            if let Err(error) = editor::check_deps(&["git", binary]) {
                toast_clone.add_toast(adw::Toast::new(&format!("{error}")));
                return;
            }

            let target = target_for(&name);
            let backup = state::backup_path(&format!("{category}-{name}"));
            let steps = vec![
                Step::Move {
                    from: target.clone(),
                    to: backup.clone(),
                },
                Step::Run {
                    program: "git".into(),
                    args: vec![
                        "clone".into(),
                        "--depth".into(),
                        "1".into(),
                        repo.clone(),
                        target.display().to_string(),
                    ],
                },
            ];
            let rollback = vec![
                Step::RemoveDir {
                    path: target.clone(),
                },
                Step::Move {
                    from: backup.clone(),
                    to: target.clone(),
                },
            ];

            let toast = toast_clone.clone();
            let rows = rows_clone.clone();
            let installed_name = name.clone();
            let backup_display = backup.display().to_string();
            let target_display = target.display().to_string();
            let action_parent = parent.clone();

            confirm::confirm(
                &parent,
                &format!("Install {installed_name}?"),
                &format!(
                    "If {target_display} already exists it is moved to {backup_display} and restored if the clone fails."
                ),
                move || {
                    let toast = toast.clone();
                    let rows = rows.clone();
                    let installed_name = installed_name.clone();
                    log_window::run(
                        &format!("Installing {installed_name}"),
                        &action_parent,
                        steps.clone(),
                        rollback.clone(),
                        move |ok| {
                            if ok {
                                editor::save_installed_config(category, &installed_name).ok();
                                for handle in rows.borrow().iter() {
                                    let active = handle.name == installed_name;
                                    handle.button.set_visible(!active);
                                    handle.check.set_visible(active);
                                }
                                toast.add_toast(adw::Toast::new(&format!(
                                    "Installed {installed_name}"
                                )));
                            } else {
                                toast.add_toast(adw::Toast::new(
                                    "Install failed, the previous config was restored",
                                ));
                            }
                        },
                    );
                },
            );
        });
    }
}
