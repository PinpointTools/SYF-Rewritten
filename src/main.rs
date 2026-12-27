mod ui;
mod upload;

use crate::ui::def::SendYourFiles;
use cpui::Options;

fn main() -> Result<(), cpui::Error> {
    let rt = tokio::runtime::Runtime::new().expect("failed to create tokio runtime");
    let _guard = rt.enter();

    cpui::run(
        Options::new("SendYourFiles").size(360, 250).min_size(360, 250),
        SendYourFiles::default(),
    )
}
