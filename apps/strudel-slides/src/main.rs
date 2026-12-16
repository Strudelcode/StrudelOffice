pub mod app;
pub mod geometry;
pub mod connectors;
pub mod presentation;
pub mod media;
pub mod navigation;
pub mod presenter;
pub mod spatial_index;
pub mod svg_export;
pub mod transitions;

fn main() {
    app::launch().expect("StrudelSlides failed to start");
}
