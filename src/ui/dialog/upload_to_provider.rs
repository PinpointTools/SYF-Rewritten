use crate::ui::def::SendYourFiles;
use cpui::Ui;

pub fn upload_to_provider_dialog(v: &mut Ui<'_>, settings: &mut SendYourFiles) -> Option<()> {
    v.dialog("upload_to_provider").children(|v| {
        v.column().gap(8).center().fill().children(|v| {
            v.heading("Upload to...");

            if v.button("Catbox").clicked() {
                settings.upload_provider = "catbox".to_string();
                v.close_dialog("upload_to_provider");
                settings.start_upload(v.waker());
            }

            if v.button("Litterbox").clicked() {
                settings.upload_provider = "litterbox".to_string();
                v.close_dialog("upload_to_provider");
                v.open_dialog("litterbox_duration");
            }

            if v.button("Buzzheavier").clicked() {
                settings.upload_provider = "buzzheavier".to_string();
                v.close_dialog("upload_to_provider");
                settings.start_upload(v.waker());
            }
        })
    })
}
