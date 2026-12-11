pub mod presentation;

fn main() {
    office_ui::launch(office_ui::AppKind::Slides).expect("StrudelSlides failed to start");
}
