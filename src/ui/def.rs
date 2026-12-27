use crate::ui::dialog::{litterbox_duration::litterbox_duration_dialog, upload_to_provider::upload_to_provider_dialog};
use cpui::{App, FileDialog, Ui};
use std::path::PathBuf;

#[derive(Default)]
pub struct SendYourFiles {
    pub upload_provider: String,
    pub upload_file_path: Option<PathBuf>,
    pub upload_litterbox_expire: String,
}

impl App for SendYourFiles {
    fn ui(&mut self, v: &mut Ui<'_>) {
        v.column().p(16).center().fill().children(|v| {
            v.card().justify_center().items_center().children(|v| {
                v.heading("Send Your Files");
                v.text("Now rewritten to Rust with CPUI.");

                v.row().gap(8).children(|v| {
                    if v.button("Select File").clicked() {
                        v.show_file_dialog("file_path_to_upload", FileDialog::open_file());
                    }

                    if v.button("Upload File").clicked() {
                        v.open_dialog("upload_to_provider");
                    }
                })
            })
        });

        if let Some([path]) = v.file_dialog_result("file_path_to_upload") {
            self.upload_file_path = Some(path.clone());
        }

        upload_to_provider_dialog(v, self);
        litterbox_duration_dialog(v, self);
    }
}
