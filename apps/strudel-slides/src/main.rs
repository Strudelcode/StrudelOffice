pub mod accessibility;
pub mod accessibility_audit;
pub mod layout_engine;

#[cfg(test)]
mod speaker_notes_matrix;
#[cfg(test)]
mod regression_tests;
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
pub mod quality;
pub mod timeline;
pub mod speaker_notes;
pub mod theme_engine;
pub mod export_profiles;
pub mod master_layout;
pub mod geometry_constraints;

fn main() {
    app::launch().expect("StrudelSlides failed to start");
}
