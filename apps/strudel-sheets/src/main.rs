pub mod app;
pub mod chart;
pub mod csv;
pub mod table;
pub mod validation;
pub mod workbook;

fn main() {
    app::launch().expect("StrudelSheets failed to start");
}
