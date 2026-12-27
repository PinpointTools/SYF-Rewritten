use cpui::{Ui};
use crate::ui::def::SendYourFiles;

pub fn litterbox_duration_dialog(v: &mut Ui<'_>, settings: &mut SendYourFiles) -> Option<()> {
    let ui = v.dialog("litterbox_duration").children(|v| {
        v.column().gap(8).center().fill().children(|v| {
            v.heading("Upload to...");

            if v.button("1 Hour").clicked() {
                settings.upload_litterbox_expire = "1h".to_string();
                v.close_dialog("litterbox_duration");
            }

            if v.button("12 Hours").clicked() {
                settings.upload_litterbox_expire = "12h".to_string();
                v.close_dialog("litterbox_duration");
            }

            if v.button("24h").clicked() {
                settings.upload_litterbox_expire = "24h".to_string();
                v.close_dialog("litterbox_duration");
            }

            if v.button("72h").clicked() {
                settings.upload_litterbox_expire = "72h".to_string();
                v.close_dialog("litterbox_duration");
            }
        })
    });
    ui
}