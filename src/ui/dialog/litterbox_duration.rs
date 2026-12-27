use crate::ui::def::SendYourFiles;
use cpui::Ui;

pub fn litterbox_duration_dialog(v: &mut Ui<'_>, settings: &mut SendYourFiles) -> Option<()> {
    v.dialog("litterbox_duration").children(|v| {
        v.column().gap(8).center().fill().children(|v| {
            v.heading("Expires after...");

            for (label, value) in [
                ("1 Hour", "1h"),
                ("12 Hours", "12h"),
                ("24h", "24h"),
                ("72h", "72h"),
            ] {
                if v.button(label).clicked() {
                    settings.upload_litterbox_expire = value.to_string();
                    v.close_dialog("litterbox_duration");
                    settings.start_upload(v.waker());
                }
            }
        })
    })
}
