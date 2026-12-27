use cpui::{FileDialog, App, Ui};

#[derive(Default)]
pub struct SendYourFiles {
    upload_provider: String,
    upload_file_path: String,
    upload_litterbox_expire: String,
}

impl App for SendYourFiles {
    fn ui(&mut self, v: &mut Ui<'_>) {
        v.column().p(16).center().fill().children(|v| {
            v.card().justify_center().items_center().children(|v| {
                v.heading("Send Your Files");
                v.text("Now rewritten to Rust with CPUI.");

                v.row().gap(8).children(|v| {
                    if v.button("Select File").clicked() {
                        v.show_file_dialog("open_file_dialog", FileDialog::open_file());
                    }

                    if v.button("Upload File").clicked() {
                        v.show_file_dialog("open_file_dialog", FileDialog::open_file());
                    }
                })
            })
        });
    }
}