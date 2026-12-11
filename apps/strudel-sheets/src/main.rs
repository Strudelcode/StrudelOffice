fn main() -> eframe_result::Result<()> {
    office_ui::launch(office_ui::AppKind::Sheets)
}

mod eframe_result {
    pub type Result<T> = std::result::Result<T, eframe::Error>;
}
