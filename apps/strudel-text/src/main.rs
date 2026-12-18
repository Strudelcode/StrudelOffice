pub mod accessibility;
pub mod app;
pub mod document;
pub mod compare;
pub mod editor;
pub mod html_import;
pub mod layout;
pub mod outline;
pub mod pagination;
pub mod rich_text;
pub mod review;
pub mod references;
pub mod spellcheck;
pub mod text_buffer;
pub mod workflow;
pub mod semantic;
pub mod navigation_model;
pub mod style_system;
pub mod merge_fields;
pub mod templates;
pub mod writing_quality;
pub mod document_insights;
pub mod document_sections;
pub mod footnotes;
pub mod bibliography;
pub mod tables;
pub mod table_layout;
pub mod typography;

#[cfg(test)]
mod merge_fields_matrix;
#[cfg(test)]
mod regression_tests;

fn main() {
    app::launch().expect("StrudelText failed to start");
}
