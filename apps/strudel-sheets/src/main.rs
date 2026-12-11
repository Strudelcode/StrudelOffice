pub mod workbook;

fn main() {
    office_ui::launch(office_ui::AppKind::Sheets).expect("StrudelSheets failed to start");
}
