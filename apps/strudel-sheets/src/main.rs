pub mod app;
pub mod workbook;

fn main() {
    app::launch().expect("StrudelSheets failed to start");
}
