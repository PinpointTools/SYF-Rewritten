use cpui::{App, Ui};

#[derive(Default)]
pub struct SendYourFiles {
    count: u32,
}

impl App for SendYourFiles {
    fn ui(&mut self, v: &mut Ui<'_>) {
        v.column().p(24).gap(12).children(|v| {
            v.heading(format_args!("Clicked {} times", self.count));
            if v.button("Add one").primary().clicked() {
                self.count += 1;
            }
        });
    }
}