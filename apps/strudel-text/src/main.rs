pub mod app;
pub mod document;
pub mod editor;
pub mod layout;
pub mod rich_text;
pub mod review;
pub mod text_buffer;

fn main() {
    app::launch().expect("StrudelText failed to start");
}
