use crate::confirm;
use crate::log_window::{self, Step};
use adw::prelude::*;
use gtk;
use parch_core::{shell, state};
use std::cell::RefCell;
use std::rc::Rc;

pub fn build_page(toast_overlay: &adw::ToastOverlay) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();

    let group = adw::PreferencesGroup::builder()
        .title("Shell setup")
        .description("Install Zsh with a pre-configured setup. Your current .zshrc is backed up.")
        .build();

    let current_row = adw::ActionRow::builder()
        .title("Current shell")
        .subtitle(shell::get_current_shell().unwrap_or_else(|| "Unknown".to_string()))
        .activatable(false)
        .build();
    group.add(&current_row);

    let selected: Rc<RefCell<Option<shell::ShellKind>>> = Rc::new(RefCell::new(None));
    let mut first_radio: Option<gtk::CheckButton> = None;

    for config in shell::SHELL_CONFIGS {
        let row = adw::ActionRow::builder()
            .title(config.name)
            .subtitle(config.description)
            .activatable(true)
            .build();

        let radio = gtk::CheckButton::builder()
            .valign(gtk::Align::Center)
            .build();

        if let Some(first) = &first_radio {
            radio.set_group(Some(first));
        } else {
            first_radio = Some(radio.clone());
        }

        row.add_suffix(&radio);

        let kind = config.kind;
        let selected = selected.clone();
        radio.connect_toggled(move |button| {
            if button.is_active() {
                *selected.borrow_mut() = Some(kind);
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
        .label("Install")
        .valign(gtk::Align::Center)
        .css_classes(["suggested-action"])
        .build();
    apply_row.add_suffix(&apply_btn);
    group.add(&apply_row);
    page.add(&group);

    let toast_clone = toast_overlay.clone();
    let current_row_clone = current_row.clone();
    let btn_ref = apply_btn.clone();

    apply_btn.connect_clicked(move |_| {
        let Some(parent) = btn_ref.root().and_downcast::<gtk::Window>() else {
            return;
        };
        let Some(kind) = *selected.borrow() else {
            toast_clone.add_toast(adw::Toast::new("Choose a shell setup first"));
            return;
        };
        let Some(user) = shell::current_user() else {
            toast_clone.add_toast(adw::Toast::new("Could not determine the current user"));
            return;
        };

        let display = if kind == shell::ShellKind::OhMyZsh {
            "Zsh + Oh My Zsh"
        } else {
            "Zsh + Zinit"
        };
        let old_shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/bash".to_string());
        let zsh_path = "/usr/bin/zsh";

        let zshrc = shell::zshrc();
        let backup_zshrc = state::backup_path("zshrc");
        let mut steps = vec![
            Step::Run {
                program: "pkexec".into(),
                args: vec![
                    "pacman".into(),
                    "-S".into(),
                    "--needed".into(),
                    "--noconfirm".into(),
                    "zsh".into(),
                ],
            },
            Step::Move {
                from: zshrc.clone(),
                to: backup_zshrc.clone(),
            },
        ];
        let mut rollback = Vec::new();

        match kind {
            shell::ShellKind::OhMyZsh => {
                let omz = shell::oh_my_zsh_dir();
                let backup_omz = state::backup_path("oh-my-zsh");
                steps.extend([
                    Step::Move {
                        from: omz.clone(),
                        to: backup_omz.clone(),
                    },
                    Step::Run {
                        program: "git".into(),
                        args: vec![
                            "clone".into(),
                            "--depth".into(),
                            "1".into(),
                            shell::OH_MY_ZSH_REPO.into(),
                            omz.display().to_string(),
                        ],
                    },
                    Step::Run {
                        program: "git".into(),
                        args: vec![
                            "clone".into(),
                            "--depth".into(),
                            "1".into(),
                            shell::POWERLEVEL10K_REPO.into(),
                            shell::powerlevel10k_dir().display().to_string(),
                        ],
                    },
                    Step::WriteFile {
                        path: zshrc.clone(),
                        content: shell::zshrc_content(kind).into(),
                        append: false,
                    },
                ]);
                rollback.push(Step::RemoveDir { path: omz.clone() });
                rollback.push(Step::Move {
                    from: backup_omz,
                    to: omz,
                });
            }
            shell::ShellKind::Zinit => {
                let zinit_parent = shell::zinit_parent();
                let backup_zinit = state::backup_path("zinit");
                steps.extend([
                    Step::Move {
                        from: zinit_parent.clone(),
                        to: backup_zinit.clone(),
                    },
                    Step::Run {
                        program: "git".into(),
                        args: vec![
                            "clone".into(),
                            "--depth".into(),
                            "1".into(),
                            shell::ZINIT_REPO.into(),
                            shell::zinit_dir().display().to_string(),
                        ],
                    },
                    Step::WriteFile {
                        path: zshrc.clone(),
                        content: shell::zshrc_content(kind).into(),
                        append: false,
                    },
                ]);
                rollback.push(Step::RemoveDir {
                    path: zinit_parent.clone(),
                });
                rollback.push(Step::Move {
                    from: backup_zinit,
                    to: zinit_parent,
                });
            }
        }

        if !old_shell.ends_with("/zsh") {
            steps.push(Step::Run {
                program: "pkexec".into(),
                args: vec![
                    "usermod".into(),
                    "-s".into(),
                    zsh_path.into(),
                    "--".into(),
                    user.clone(),
                ],
            });
            rollback.insert(
                0,
                Step::Run {
                    program: "pkexec".into(),
                    args: vec![
                        "usermod".into(),
                        "-s".into(),
                        old_shell.clone(),
                        "--".into(),
                        user.clone(),
                    ],
                },
            );
        }

        rollback.push(Step::RemoveFile { path: zshrc.clone() });
        rollback.push(Step::Move {
            from: backup_zshrc,
            to: zshrc,
        });

        let toast = toast_clone.clone();
        let current_row = current_row_clone.clone();
        let action_parent = parent.clone();

        confirm::confirm(
            &parent,
            &format!("Install {display}?"),
            "This installs zsh, writes a new .zshrc, and changes your login shell. Existing files are backed up and restored if the install fails.",
            move || {
                let toast = toast.clone();
                let current_row = current_row.clone();
                log_window::run(
                    &format!("Installing {display}"),
                    &action_parent,
                    steps.clone(),
                    rollback.clone(),
                    move |ok| {
                        if ok {
                            toast.add_toast(adw::Toast::new(&format!("Installed {display}")));
                            current_row.set_subtitle(zsh_path);
                        } else {
                            toast.add_toast(adw::Toast::new(
                                "Shell setup failed, changes were rolled back",
                            ));
                        }
                    },
                );
            },
        );
    });

    page
}
