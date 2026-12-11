fn main() {
    if let Err(error) = office_ui::launch(office_ui::AppKind::Sheets) {
        eprintln!("StrudelSheets failed to start: {error}");
        std::process::exit(1);
    }
}
