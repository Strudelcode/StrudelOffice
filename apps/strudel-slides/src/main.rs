fn main() {
    if let Err(error) = office_ui::launch(office_ui::AppKind::Slides) {
        eprintln!("StrudelSlides failed to start: {error}");
        std::process::exit(1);
    }
}
