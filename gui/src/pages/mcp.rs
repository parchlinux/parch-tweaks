use crate::confirm;
use crate::log_window::{self, Step};
use adw::prelude::*;
use gtk::{self, gdk, glib};
use parch_core::mcp::{self, AgentId, AgentStatus};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::mpsc;
use std::time::Duration;

type SwitchHandle = (AgentId, adw::SwitchRow);

pub fn build_page(toast_overlay: &adw::ToastOverlay) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();

    let server_group = adw::PreferencesGroup::builder()
        .title("MCP server")
        .description("Enable the Parch MCP server for coding agents. It exposes read-only system and package information.")
        .build();

    let server_row = adw::ActionRow::builder()
        .title("parch-ops-server")
        .activatable(false)
        .build();

    let server_buttons = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let install_btn = gtk::Button::with_label("Install");
    let remove_btn = gtk::Button::with_label("Remove");
    let refresh_btn = gtk::Button::with_label("Refresh");
    server_buttons.append(&install_btn);
    server_buttons.append(&remove_btn);
    server_buttons.append(&refresh_btn);
    server_row.add_suffix(&server_buttons);
    server_group.add(&server_row);
    page.add(&server_group);

    let switches: Rc<RefCell<Vec<SwitchHandle>>> = Rc::new(RefCell::new(Vec::new()));
    let guard = Rc::new(Cell::new(false));
    let server_available = mcp::server_installed();

    let agents_group = adw::PreferencesGroup::builder()
        .title("Agents")
        .description("Restart an agent after changing its configuration.")
        .build();

    for info in mcp::agents() {
        let row = adw::SwitchRow::builder()
            .title(info.name)
            .subtitle(format!(
                "{} - {}",
                status_text(info.status),
                info.config_path.display()
            ))
            .active(info.status == AgentStatus::Configured)
            .build();

        if !info.detail.is_empty() {
            row.set_tooltip_text(Some(&info.detail));
        }

        let managed = mcp::managed(info.id);
        if info.status == AgentStatus::Configured && !managed {
            row.set_subtitle(&format!(
                "Configured outside parch-tweaks - {}",
                info.config_path.display()
            ));
        }

        let can_toggle = (info.status == AgentStatus::Configured && managed)
            || (server_available && info.detected && info.status == AgentStatus::NotConfigured);
        row.set_sensitive(can_toggle);

        switches.borrow_mut().push((info.id, row.clone()));
        agents_group.add(&row);

        let id = info.id;
        let guard = guard.clone();
        let switches = switches.clone();
        let toast = toast_overlay.clone();

        row.connect_active_notify(move |row| {
            if guard.get() {
                return;
            }

            let enable = row.is_active();
            let current = mcp::agents()
                .into_iter()
                .find(|agent| agent.id == id)
                .map(|agent| agent.status);

            match (enable, current) {
                (true, Some(AgentStatus::NotConfigured))
                | (false, Some(AgentStatus::Configured)) => {}
                _ => {
                    refresh_switches(&switches, &guard);
                    return;
                }
            }

            row.set_sensitive(false);
            let row = row.clone();
            let guard = guard.clone();
            let switches = switches.clone();
            let toast = toast.clone();

            spawn_action(vec![id], enable, move |results| {
                for (name, result) in results {
                    if let Err(error) = result {
                        toast.add_toast(adw::Toast::new(&format!("{name}: {error}")));
                    }
                }
                row.set_sensitive(true);
                refresh_switches(&switches, &guard);
            });
        });
    }

    page.add(&agents_group);

    let bulk = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    bulk.set_halign(gtk::Align::End);
    let enable_all = gtk::Button::with_label("Enable all detected");
    let disable_all = gtk::Button::with_label("Disable all");
    bulk.append(&enable_all);
    bulk.append(&disable_all);

    let actions_group = adw::PreferencesGroup::builder().title("All agents").build();
    let actions_row = adw::ActionRow::builder()
        .title("Detected agents")
        .activatable(false)
        .build();
    actions_row.add_suffix(&bulk);
    actions_group.add(&actions_row);
    page.add(&actions_group);

    let enable_guard = guard.clone();
    let enable_switches = switches.clone();
    let enable_toast = toast_overlay.clone();
    let enable_btn_ref = enable_all.clone();
    let disable_btn_ref = disable_all.clone();
    enable_all.connect_clicked(move |_| {
        if !mcp::server_installed() {
            enable_toast.add_toast(adw::Toast::new("Install parch-mcp first"));
            return;
        }
        let ids: Vec<AgentId> = mcp::agents()
            .into_iter()
            .filter(|agent| agent.detected && agent.status == AgentStatus::NotConfigured)
            .map(|agent| agent.id)
            .collect();
        if ids.is_empty() {
            enable_toast.add_toast(adw::Toast::new("No unconfigured agents detected"));
            return;
        }

        enable_btn_ref.set_sensitive(false);
        disable_btn_ref.set_sensitive(false);
        let enable_btn = enable_btn_ref.clone();
        let disable_btn = disable_btn_ref.clone();
        let guard = enable_guard.clone();
        let switches = enable_switches.clone();
        let toast = enable_toast.clone();

        spawn_action(ids, true, move |results| {
            report_results(&toast, &results);
            enable_btn.set_sensitive(true);
            disable_btn.set_sensitive(true);
            refresh_switches(&switches, &guard);
        });
    });

    let disable_guard = guard.clone();
    let disable_switches = switches.clone();
    let disable_toast = toast_overlay.clone();
    let enable_btn2 = enable_all.clone();
    let disable_btn2 = disable_all.clone();
    disable_all.connect_clicked(move |_| {
        let ids: Vec<AgentId> = mcp::agents()
            .into_iter()
            .filter(|agent| agent.status == AgentStatus::Configured)
            .map(|agent| agent.id)
            .collect();
        if ids.is_empty() {
            disable_toast.add_toast(adw::Toast::new("No configured agents"));
            return;
        }

        enable_btn2.set_sensitive(false);
        disable_btn2.set_sensitive(false);
        let enable_btn = enable_btn2.clone();
        let disable_btn = disable_btn2.clone();
        let guard = disable_guard.clone();
        let switches = disable_switches.clone();
        let toast = disable_toast.clone();

        spawn_action(ids, false, move |results| {
            report_results(&toast, &results);
            enable_btn.set_sensitive(true);
            disable_btn.set_sensitive(true);
            refresh_switches(&switches, &guard);
        });
    });

    let install_parent = server_row.clone();
    let install_btn_ref = install_btn.clone();
    let remove_btn_ref = remove_btn.clone();
    let install_toast = toast_overlay.clone();
    let install_switches = switches.clone();
    let install_guard = guard.clone();
    install_btn.connect_clicked(move |_| {
        let Some(parent) = install_btn_ref.root().and_downcast::<gtk::Window>() else {
            return;
        };
        let row = install_parent.clone();
        let install = install_btn_ref.clone();
        let remove = remove_btn_ref.clone();
        let toast = install_toast.clone();
        let switches = install_switches.clone();
        let guard = install_guard.clone();
        let action_parent = parent.clone();

        confirm::confirm(
            &parent,
            "Install parch-mcp?",
            "This installs the Parch MCP server and its Python dependencies from the configured repositories.",
            move || {
                let row = row.clone();
                let install = install.clone();
                let remove = remove.clone();
                let toast = toast.clone();
                let switches = switches.clone();
                let guard = guard.clone();

                log_window::run(
                    "Installing parch-mcp",
                    &action_parent,
                    vec![Step::Run {
                        program: "pkexec".into(),
                        args: vec![
                            "pacman".into(),
                            "-S".into(),
                            "--needed".into(),
                            "--noconfirm".into(),
                            "parch-mcp".into(),
                        ],
                    }],
                    Vec::new(),
                    move |ok| {
                        refresh_server(&row, &install, &remove);
                        refresh_switches(&switches, &guard);
                        if ok {
                            toast.add_toast(adw::Toast::new("Installed parch-mcp"));
                        } else {
                            toast.add_toast(adw::Toast::new(
                                "Could not install parch-mcp, see the log",
                            ));
                        }
                    },
                );
            },
        );
    });

    let remove_parent = server_row.clone();
    let install_btn_ref = install_btn.clone();
    let remove_btn_ref = remove_btn.clone();
    let remove_toast = toast_overlay.clone();
    let remove_switches = switches.clone();
    let remove_guard = guard.clone();
    remove_btn.connect_clicked(move |_| {
        let Some(parent) = remove_btn_ref.root().and_downcast::<gtk::Window>() else {
            return;
        };
        let row = remove_parent.clone();
        let install = install_btn_ref.clone();
        let remove = remove_btn_ref.clone();
        let toast = remove_toast.clone();
        let switches = remove_switches.clone();
        let guard = remove_guard.clone();
        let action_parent = parent.clone();

        confirm::confirm(
            &parent,
            "Remove parch-mcp?",
            "Agents configured to use parch-ops-server will stop working. Disable them first if you want to keep their configs clean.",
            move || {
                let row = row.clone();
                let install = install.clone();
                let remove = remove.clone();
                let toast = toast.clone();
                let switches = switches.clone();
                let guard = guard.clone();

                log_window::run(
                    "Removing parch-mcp",
                    &action_parent,
                    vec![Step::Run {
                        program: "pkexec".into(),
                        args: vec![
                            "pacman".into(),
                            "-R".into(),
                            "--noconfirm".into(),
                            "parch-mcp".into(),
                        ],
                    }],
                    Vec::new(),
                    move |ok| {
                        refresh_server(&row, &install, &remove);
                        refresh_switches(&switches, &guard);
                        if ok {
                            toast.add_toast(adw::Toast::new("Removed parch-mcp"));
                        } else {
                            toast.add_toast(adw::Toast::new(
                                "Could not remove parch-mcp, see the log",
                            ));
                        }
                    },
                );
            },
        );
    });

    let refresh_row = server_row.clone();
    let refresh_install = install_btn.clone();
    let refresh_remove = remove_btn.clone();
    let refresh_switches_ref = switches.clone();
    let refresh_guard = guard.clone();
    refresh_btn.connect_clicked(move |_| {
        refresh_server(&refresh_row, &refresh_install, &refresh_remove);
        refresh_switches(&refresh_switches_ref, &refresh_guard);
    });

    refresh_server(&server_row, &install_btn, &remove_btn);
    refresh_switches(&switches, &guard);

    let samples_group = adw::PreferencesGroup::builder()
        .title("Sample configuration")
        .description("Copy the entry for your agent if you prefer to edit the file yourself.")
        .build();

    let sample_ids = [
        AgentId::Codex,
        AgentId::ClaudeCode,
        AgentId::Antigravity,
        AgentId::AntigravityCli,
        AgentId::OpenCode,
    ];
    let labels = [
        "Codex",
        "Claude Code",
        "Antigravity IDE",
        "Antigravity CLI",
        "OpenCode",
        "Generic",
    ];

    let dropdown = gtk::DropDown::from_strings(&labels);
    let buffer = gtk::TextBuffer::new(None);
    buffer.set_text(&mcp::snippet(sample_ids[0]));
    let sample_view = gtk::TextView::builder()
        .buffer(&buffer)
        .editable(false)
        .monospace(true)
        .build();
    let sample_scroll = gtk::ScrolledWindow::builder()
        .child(&sample_view)
        .min_content_height(220)
        .build();

    let buffer_ref = buffer.clone();
    dropdown.connect_selected_notify(move |dropdown| {
        let index = dropdown.selected() as usize;
        let text = match sample_ids.get(index) {
            Some(id) => mcp::snippet(*id),
            None => mcp::generic_snippet(),
        };
        buffer_ref.set_text(&text);
    });

    let copy_btn = gtk::Button::with_label("Copy");
    let buffer_ref = buffer.clone();
    copy_btn.connect_clicked(move |_| {
        let text = buffer_ref
            .text(&buffer_ref.start_iter(), &buffer_ref.end_iter(), false)
            .to_string();
        if let Some(display) = gdk::Display::default() {
            display.clipboard().set_text(&text);
        }
    });

    let sample_box = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(8)
        .build();
    sample_box.append(&dropdown);
    sample_box.append(&sample_scroll);
    sample_box.append(&copy_btn);
    samples_group.add(&sample_box);
    page.add(&samples_group);

    let notes = adw::PreferencesGroup::builder().title("Notes").build();
    for text in [
        "The server runs as your user and exposes read-only diagnostics.",
        "Only the parch-linux entry is added or removed. Other entries are left alone.",
        "parch-ops-server is licensed under AGPL-3.0-or-later.",
    ] {
        let row = adw::ActionRow::builder()
            .title(text)
            .activatable(false)
            .build();
        notes.add(&row);
    }
    page.add(&notes);

    page
}

fn status_text(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::NotDetected => "Not detected",
        AgentStatus::NotConfigured => "Not configured",
        AgentStatus::Configured => "Configured",
        AgentStatus::ConfiguredDifferently => "Existing entry differs",
        AgentStatus::Malformed => "Config file is malformed",
    }
}

fn refresh_server(row: &adw::ActionRow, install: &gtk::Button, remove: &gtk::Button) {
    let installed = mcp::server_installed();
    let subtitle = if installed {
        match mcp::server_version() {
            Some(version) => format!("Installed, version {version}"),
            None => "Installed".to_string(),
        }
    } else {
        "Not installed. Install parch-mcp to enable agents.".to_string()
    };
    row.set_subtitle(&subtitle);
    install.set_visible(!installed);
    remove.set_visible(installed);
}

fn refresh_switches(switches: &Rc<RefCell<Vec<SwitchHandle>>>, guard: &Rc<Cell<bool>>) {
    guard.set(true);
    let agents = mcp::agents();
    let server_available = mcp::server_installed();

    for (id, row) in switches.borrow().iter() {
        let Some(info) = agents.iter().find(|agent| agent.id == *id) else {
            continue;
        };
        let configured = info.status == AgentStatus::Configured;
        let managed = mcp::managed(info.id);
        if configured && !managed {
            row.set_subtitle(&format!(
                "Configured outside parch-tweaks - {}",
                info.config_path.display()
            ));
        } else {
            row.set_subtitle(&format!(
                "{} - {}",
                status_text(info.status),
                info.config_path.display()
            ));
        }
        row.set_active(configured);
        let can_toggle = (configured && managed)
            || (server_available && info.detected && info.status == AgentStatus::NotConfigured);
        row.set_sensitive(can_toggle);
    }

    guard.set(false);
}

fn report_results(toast: &adw::ToastOverlay, results: &[(String, Result<(), String>)]) {
    let failures = results.iter().filter(|(_, result)| result.is_err()).count();
    let successes = results.len() - failures;

    if failures == 0 {
        toast.add_toast(adw::Toast::new(&format!("Updated {successes} agent(s)")));
        return;
    }

    if let Some(item) = results.iter().find(|(_, result)| result.is_err()) {
        if let Err(error) = &item.1 {
            toast.add_toast(adw::Toast::new(&format!(
                "{successes} updated, {}: {error}",
                item.0
            )));
        }
    }
}

fn spawn_action<F>(ids: Vec<AgentId>, enable: bool, done: F)
where
    F: FnOnce(Vec<(String, Result<(), String>)>) + 'static,
{
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut results = Vec::new();
        for id in ids {
            let result = if enable {
                mcp::apply(id)
            } else {
                mcp::remove(id)
            };
            results.push((
                id.name().to_string(),
                result.map_err(|error| error.to_string()),
            ));
        }
        let _ = tx.send(results);
    });

    let mut done = Some(done);
    glib::timeout_add_local(Duration::from_millis(50), move || match rx.try_recv() {
        Ok(results) => {
            if let Some(done) = done.take() {
                done(results);
            }
            glib::ControlFlow::Break
        }
        Err(mpsc::TryRecvError::Empty) => glib::ControlFlow::Continue,
        Err(mpsc::TryRecvError::Disconnected) => {
            if let Some(done) = done.take() {
                done(vec![(
                    "worker".to_string(),
                    Err("worker exited".to_string()),
                )]);
            }
            glib::ControlFlow::Break
        }
    });
}
