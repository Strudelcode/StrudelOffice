pub mod app;
pub mod audit;
pub mod chart;
pub mod conditional_formatting;
pub mod data_tools;
pub mod csv;
pub mod formula_ast;
pub mod financial;
pub mod named_ranges;
pub mod pivot;
pub mod solver;
pub mod statistics;
pub mod table;
pub mod what_if;
pub mod validation;
pub mod validation_registry;
pub mod workbook_protection;
pub mod workbook;
pub mod query_engine;
pub mod scenario_engine;
pub mod import_pipeline;
pub mod lookup_engine;
pub mod calc_scheduler;
pub mod dependency_graph;
pub mod date_time;
pub mod cell_address;

#[cfg(test)]
mod dependency_graph_matrix;
#[cfg(test)]
mod regression_tests;

fn main() {
    app::launch().expect("StrudelSheets failed to start");
}
