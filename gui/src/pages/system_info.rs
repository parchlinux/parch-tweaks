use adw::prelude::*;
use gtk;
use parch_core::{packages, system};
use std::process::Command;

pub fn build_page() -> adw::PreferencesPage {
    let page = adw::PreferencesPage::new();

    let info = system::get_system_info();

    let system_group = adw::PreferencesGroup::builder().title("System").build();

    let mut rows: Vec<(&str, String)> = vec![
        ("Operating System", info.os_name),
        ("Version", info.os_version),
        ("Kernel", info.kernel),
        ("Shell", info.shell),
        (
            "Emoji Set",
            info.emoji_set.unwrap_or_else(|| "None".to_string()),
        ),
        (
            "AUR Helper",
            info.aur_helper.unwrap_or_else(|| "None".to_string()),
        ),
    ];
    if !info.variant.is_empty() {
        rows.insert(2, ("Variant", info.variant));
    }

    for (label, value) in &rows {
        let row = adw::ActionRow::builder()
            .title(*label)
            .subtitle(value.as_str())
            .activatable(false)
            .build();
        system_group.add(&row);
    }
    page.add(&system_group);

    let tools_group = adw::PreferencesGroup::builder()
        .title("Parch tools")
        .build();

    let tools = [
        ("Driver Manager", "parch-driver-manager"),
        ("Kernel Manager", "parch-kernel-manager"),
        ("Mirror Manager", "mirrorman"),
    ];

    for (name, binary) in &tools {
        let path = packages::binary_path(binary);

        let row = if path.is_some() {
            adw::ActionRow::builder()
                .title(*name)
                .subtitle("Open")
                .activatable(true)
                .build()
        } else {
            adw::ActionRow::builder()
                .title(*name)
                .subtitle("Not installed")
                .activatable(false)
                .build()
        };

        if let Some(path) = path {
            let arrow = gtk::Image::from_icon_name("go-next-symbolic");
            row.add_suffix(&arrow);

            row.connect_activated(move |_| {
                let _ = Command::new(&path).spawn();
            });
        } else {
            let warning = gtk::Image::from_icon_name("dialog-warning-symbolic");
            warning.add_css_class("warning");
            row.add_suffix(&warning);
        }

        tools_group.add(&row);
    }

    page.add(&tools_group);
    page
}
