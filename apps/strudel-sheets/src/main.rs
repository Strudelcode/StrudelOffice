pub mod app;
pub mod chart;
pub mod conditional_formatting;
pub mod data_tools;
pub mod csv;
pub mod formula_ast;
pub mod named_ranges;
pub mod pivot;
pub mod table;
pub mod validation;
pub mod workbook;

fn main() {
    app::launch().expect("StrudelSheets failed to start");
}
