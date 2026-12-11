pub mod app;
pub mod presentation;

fn main() {
    app::launch().expect("StrudelSlides failed to start");
}
