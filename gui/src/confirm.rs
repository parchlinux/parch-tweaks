use adw::prelude::*;
use gtk;

pub fn confirm<F>(parent: &impl IsA<gtk::Window>, heading: &str, body: &str, action: F)
where
    F: Fn() + 'static,
{
    let dialog = adw::MessageDialog::builder()
        .transient_for(parent)
        .modal(true)
        .heading(heading)
        .body(body)
        .build();

    dialog.add_response("cancel", "Cancel");
    dialog.add_response("continue", "Continue");
    dialog.set_response_appearance("continue", adw::ResponseAppearance::Destructive);
    dialog.set_default_response(Some("cancel"));
    dialog.set_close_response("cancel");

    dialog.connect_response(None, move |dialog, response| {
        if response == "continue" {
            action();
        }
        dialog.close();
    });

    dialog.present();
}
