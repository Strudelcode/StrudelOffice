pub mod app;
pub mod csv;
pub mod workbook;

fn main() {
    app::launch().expect("StrudelSheets failed to start");
}
