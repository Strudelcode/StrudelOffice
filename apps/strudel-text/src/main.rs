pub mod accessibility;
pub mod autosave;
pub mod app;
pub mod document;
pub mod compare;
pub mod editor;
pub mod layout;
pub mod outline;
pub mod rich_text;
pub mod review;
pub mod text_buffer;

fn main() {
    app::launch().expect("StrudelText failed to start");
}
