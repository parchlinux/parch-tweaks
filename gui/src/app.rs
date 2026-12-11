use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{self, glib};

use crate::pages::{aur, editors, emoji, fonts, mcp, shell, system_info};

pub fn build_ui(app: &adw::Application) {
    let window = AppWindow::new(app);
    window.present();
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct AppWindow;

    #[glib::object_subclass]
    impl ObjectSubclass for AppWindow {
        const NAME: &'static str = "ParchTweaksWindow";
        type Type = super::AppWindow;
        type ParentType = adw::ApplicationWindow;
    }

    impl ObjectImpl for AppWindow {}
    impl WidgetImpl for AppWindow {}
    impl WindowImpl for AppWindow {}
    impl ApplicationWindowImpl for AppWindow {}
    impl AdwApplicationWindowImpl for AppWindow {}
}

glib::wrapper! {
    pub struct AppWindow(ObjectSubclass<imp::AppWindow>)
        @extends adw::ApplicationWindow, gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::Native, gtk::Root;
}

impl AppWindow {
    pub fn new(app: &adw::Application) -> Self {
        let win: Self = glib::Object::builder()
            .property("application", app)
            .property("title", "Parch Linux Tweaks")
            .property("default-width", 980)
            .property("default-height", 720)
            .build();

        let quit_action = gtk::gio::ActionEntry::builder("quit")
            .activate(|app: &adw::Application, _, _| app.quit())
            .build();
        app.add_action_entries([quit_action]);
        app.set_accels_for_action("app.quit", &["<Primary>q"]);

        let title_widget = adw::WindowTitle::new("Parch Tweaks", "");
        let header = adw::HeaderBar::builder()
            .title_widget(&title_widget)
            .build();

        let menu = gtk::gio::Menu::new();
        menu.append_item(&gtk::gio::MenuItem::new(
            Some("About Parch Tweaks"),
            Some("app.about"),
        ));
        menu.append_item(&gtk::gio::MenuItem::new(Some("Quit"), Some("app.quit")));
        let menu_btn = gtk::MenuButton::builder()
            .icon_name("open-menu-symbolic")
            .tooltip_text("Main Menu")
            .menu_model(&menu)
            .build();
        header.pack_end(&menu_btn);

        let toast_overlay = adw::ToastOverlay::new();
        toast_overlay.set_vexpand(true);

        let split = adw::NavigationSplitView::builder()
            .min_sidebar_width(200.0)
            .max_sidebar_width(280.0)
            .sidebar_width_fraction(0.22)
            .build();
        split.set_vexpand(true);
        split.set_hexpand(true);

        let toggle = gtk::ToggleButton::builder()
            .icon_name("sidebar-show-symbolic")
            .tooltip_text("Toggle Sidebar")
            .build();
        toggle.add_css_class("flat");
        header.pack_start(&toggle);
        toggle.set_visible(split.is_collapsed());
        split
            .bind_property("show-content", &toggle, "active")
            .transform_to(|_, show_content: bool| Some(!show_content))
            .transform_from(|_, active: bool| Some(!active))
            .flags(glib::BindingFlags::BIDIRECTIONAL | glib::BindingFlags::SYNC_CREATE)
            .build();
        let toggle_ref = toggle.clone();
        split.connect_collapsed_notify(move |split| {
            toggle_ref.set_visible(split.is_collapsed());
        });

        let sidebar = gtk::ListBox::builder()
            .css_classes(["navigation-sidebar"])
            .selection_mode(gtk::SelectionMode::Browse)
            .build();
        let sidebar_scrolled = gtk::ScrolledWindow::builder()
            .child(&sidebar)
            .vexpand(true)
            .hscrollbar_policy(gtk::PolicyType::Never)
            .build();

        let stack = gtk::Stack::new();
        stack.set_transition_type(gtk::StackTransitionType::Crossfade);
        stack.set_transition_duration(180);
        stack.set_vexpand(true);
        stack.set_hexpand(true);

        let page_data = vec![
            (
                "face-smile-symbolic",
                "Emoji",
                "emoji",
                "Emoji",
                emoji::build_page(&toast_overlay),
            ),
            (
                "system-software-install-symbolic",
                "AUR Helper",
                "aur",
                "AUR Helper",
                aur::build_page(&toast_overlay),
            ),
            (
                "accessories-text-editor-symbolic",
                "Editors",
                "editors",
                "Editor Configurations",
                editors::build_page(&toast_overlay),
            ),
            (
                "preferences-desktop-font-symbolic",
                "Fonts",
                "fonts",
                "Fonts",
                fonts::build_page(&toast_overlay),
            ),
            (
                "utilities-terminal-symbolic",
                "Shell",
                "shell",
                "Shell",
                shell::build_page(&toast_overlay),
            ),
            (
                "system-run-symbolic",
                "AI Agents",
                "mcp",
                "AI Coding Agents",
                mcp::build_page(&toast_overlay),
            ),
            (
                "dialog-information-symbolic",
                "System Info",
                "system_info",
                "System Information",
                system_info::build_page(),
            ),
        ];

        for (index, (icon_name, label, tag, _title, page)) in page_data.iter().enumerate() {
            stack.add_named(page, Some(tag));

            let icon = gtk::Image::from_icon_name(icon_name);
            icon.set_pixel_size(16);

            let text = gtk::Label::builder().label(*label).xalign(0.0).build();

            let row_box = gtk::Box::builder()
                .spacing(12)
                .margin_top(8)
                .margin_bottom(8)
                .margin_start(12)
                .margin_end(12)
                .build();
            row_box.append(&icon);
            row_box.append(&text);

            let row = gtk::ListBoxRow::builder()
                .child(&row_box)
                .activatable(true)
                .build();
            sidebar.append(&row);

            if index == 0 {
                sidebar.select_row(Some(&row));
            }
        }

        title_widget.set_subtitle(page_data[0].3);

        let stack_ref = stack.clone();
        let split_ref = split.clone();
        let title_ref = title_widget.clone();
        let page_data_ref = page_data.clone();
        sidebar.connect_row_activated(move |list, row| {
            list.select_row(Some(row));
            let index = row.index() as usize;
            if let Some((_, _, tag, page_title, _)) = page_data_ref.get(index) {
                stack_ref.set_visible_child_name(tag);
                title_ref.set_subtitle(page_title);
                if split_ref.is_collapsed() {
                    split_ref.set_show_content(true);
                }
            }
        });

        let sidebar_page = adw::NavigationPage::builder()
            .title("Parch Tweaks")
            .child(&sidebar_scrolled)
            .build();
        let content_page = adw::NavigationPage::builder()
            .title("")
            .child(&stack)
            .build();

        split.set_sidebar(Some(&sidebar_page));
        split.set_content(Some(&content_page));

        let toolbar = adw::ToolbarView::new();
        toolbar.set_vexpand(true);
        toolbar.add_top_bar(&header);
        toolbar.set_content(Some(&split));

        toast_overlay.set_child(Some(&toolbar));
        win.set_content(Some(&toast_overlay));
        win
    }
}
