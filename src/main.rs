mod ui;

use cpui::{Options};
use crate::ui::def::{SendYourFiles};

fn main() -> Result<(), cpui::Error> {
    cpui::run(Options::new("SendYourFiles").size(360, 250), SendYourFiles::default())
}