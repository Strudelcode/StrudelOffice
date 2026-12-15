pub mod app;
pub mod presentation;
pub mod spatial_index;

fn main() {
    app::launch().expect("StrudelSlides failed to start");
}
