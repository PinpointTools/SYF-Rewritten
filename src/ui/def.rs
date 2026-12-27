use crate::ui::dialog::{
    litterbox_duration::litterbox_duration_dialog, upload_to_provider::upload_to_provider_dialog,
};
use crate::upload::to_services::{UploadRequest, upload_box, upload_buzzheavier};
use cpui::{App, FileDialog, Ui, Waker};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};

#[derive(Default)]
pub struct SendYourFiles {
    pub upload_provider: String,
    pub upload_file_path: Option<PathBuf>,
    pub upload_litterbox_expire: String,
    // Plain text shown in the UI: empty, "Uploading...", the URL, or "Error: ...".
    pub status: String,
    // Receives the finished message from the background upload task.
    upload_rx: Option<Receiver<String>>,
}

impl SendYourFiles {
    pub fn start_upload(&mut self, waker: Waker) {
        let req = UploadRequest {
            provider: self.upload_provider.clone(),
            file_path: self.upload_file_path.clone(),
            litterbox_expire: self.upload_litterbox_expire.clone(),
        };

        // A channel lets the background upload send one message back to the UI.
        let (tx, rx) = mpsc::channel();
        self.upload_rx = Some(rx);
        self.status = "Uploading...".to_string();

        // Run the upload in the background so the window doesn't freeze.
        tokio::spawn(async move {
            let result = if req.provider == "buzzheavier" {
                upload_buzzheavier(&req).await
            } else {
                upload_box(&req).await
            };

            let message = match result {
                Ok(url) => url,
                Err(err) => format!("Error: {err}"),
            };

            let _ = tx.send(message);
            waker.wake(); // Tell the UI to redraw now that we have a result.
        });
    }
}

impl App for SendYourFiles {
    fn ui(&mut self, v: &mut Ui<'_>) {
        // Check if the background upload sent us a result.
        if let Some(rx) = &self.upload_rx {
            if let Ok(message) = rx.try_recv() {
                if !message.starts_with("Error: ") {
                    v.copy_text(&message);
                }
                self.status = message;
                self.upload_rx = None;
            }
        }

        v.column().p(16).center().fill().children(|v| {
            v.card().justify_center().items_center().children(|v| {
                v.heading("Send Your Files");
                v.text("Now rewritten to Rust with CPUI.");

                v.row().gap(8).children(|v| {
                    if v.button("Select File").clicked() {
                        v.show_file_dialog("file_path_to_upload", FileDialog::open_file());
                    }

                    if v.button("Upload File")
                        .disabled(self.upload_file_path.is_none())
                        .clicked()
                    {
                        v.open_dialog("upload_to_provider");
                    }
                });

                if !self.status.is_empty() {
                    v.text(&self.status);
                }
            })
        });

        if let Some([path]) = v.file_dialog_result("file_path_to_upload") {
            self.upload_file_path = Some(path.clone());
        }

        upload_to_provider_dialog(v, self);
        litterbox_duration_dialog(v, self);
    }
}
