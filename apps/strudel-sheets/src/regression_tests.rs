//! Cross-module regression checks for StrudelSheets query/import foundations.
use super::calc_scheduler::*;
use super::import_pipeline::*;
use super::query_engine::*;
use super::scenario_engine::*;
use std::collections::BTreeMap;

fn table()->QueryTable{
 QueryTable{
  headers:vec!["Department".into(),"Revenue".into(),"Active".into()],
  rows:vec![
   vec![QueryValue::Text("Sales".into()),QueryValue::Number(120.0),QueryValue::Boolean(true)],
   vec![QueryValue::Text("Support".into()),QueryValue::Number(80.0),QueryValue::Boolean(true)],
   vec![QueryValue::Text("Sales".into()),QueryValue::Number(150.0),QueryValue::Boolean(false)],
   vec![QueryValue::Text("Research".into()),QueryValue::Empty,QueryValue::Boolean(true)],
  ],
 }
}
#[test]
fn query_projection_does_not_mutate_source(){
 let source=table();let before=source.clone();
 let plan=QueryPlan{projection:Some(vec![0,1]),..Default::default()};
 let result=execute(&source,&plan).unwrap();
 assert_eq!(result.headers,vec!["Department","Revenue"]);
 assert_eq!(source,before);
}
#[test]
fn query_multi_sort_is_stable(){
 let source=table();
 let plan=QueryPlan{sort:vec![
  SortKey{column:0,direction:SortDirection::Ascending},
  SortKey{column:1,direction:SortDirection::Descending},
 ],..Default::default()};
 let result=execute(&source,&plan).unwrap();
 assert_eq!(result.rows[0][1],QueryValue::Number(150.0));
 assert_eq!(result.rows[1][1],QueryValue::Number(120.0));
}
#[test]
fn query_pagination_keeps_total_match_count(){
 let result=execute(&table(),&QueryPlan{offset:1,limit:Some(2),..Default::default()}).unwrap();
 assert_eq!(result.total_matches,4);
 assert_eq!(result.rows.len(),2);
}
#[test]
fn aggregate_count_and_average_handle_empty_cells(){
 let values=vec![QueryValue::Number(2.0),QueryValue::Empty,QueryValue::Number(4.0)];
 assert_eq!(aggregate(&values,AggregateKind::Count).unwrap().value,QueryValue::Number(2.0));
 assert_eq!(aggregate(&values,AggregateKind::Average).unwrap().value,QueryValue::Number(3.0));
}
#[test]
fn query_filter_supports_boolean_values(){
 let predicate=Predicate{column:2,operation:CompareOp::Equal,operand:QueryValue::Boolean(true),case_sensitive:false};
 assert!(predicate.matches(&QueryValue::Boolean(true)));
 assert!(!predicate.matches(&QueryValue::Boolean(false)));
}
#[test]
fn import_detects_quoted_line_breaks(){
 let result=parse("name,description\nA,\"first line\nsecond line\"",&ImportOptions::default()).unwrap();
 assert_eq!(result.rows[0][1],"first line\nsecond line");
}
#[test]
fn import_rejects_row_limit_before_unbounded_growth(){
 let options=ImportOptions{max_rows:1,..Default::default()};
 assert_eq!(parse("a\n1\n2",&options),Err(ImportError::TooManyRows));
}
#[test]
fn import_inference_distinguishes_boolean_and_text(){
 assert_eq!(infer_type(&["true".into(),"false".into()]),InferredType::Boolean);
 assert_eq!(infer_type(&["true".into(),"maybe".into()]),InferredType::Mixed);
}
#[test]
fn scenario_overlay_reads_baseline_when_unchanged(){
 let address=CellAddress::new(0,4,2);
 let baseline=BTreeMap::from([(address.clone(),ScenarioValue::Number(25.0))]);
 let mut scenarios=ScenarioBook::new();
 let id=scenarios.create("Base case","",7).unwrap();
 let overlay=scenarios.apply(id,&baseline,7).unwrap();
 assert_eq!(overlay.get(&address),Some(&ScenarioValue::Number(25.0)));
 assert_eq!(overlay.changed_cells(),0);
}
#[test]
fn scenario_merge_can_preserve_existing_target_value(){
 let address=CellAddress::new(0,1,1);
 let mut scenarios=ScenarioBook::new();
 let source=scenarios.create("Source","",1).unwrap();
 let target=scenarios.create("Target","",1).unwrap();
 scenarios.set_change(source,address.clone(),ScenarioValue::Number(2.0)).unwrap();
 scenarios.set_change(target,address.clone(),ScenarioValue::Number(1.0)).unwrap();
 assert_eq!(merge_scenarios(&mut scenarios,source,target,false).unwrap(),0);
 assert_eq!(scenarios.get(target).unwrap().changes[&address],ScenarioValue::Number(1.0));
}
#[test]
fn scheduler_promotes_visible_cells(){
 let mut scheduler=CalculationScheduler::default();
 scheduler.schedule(CalcNode(10),CalcPriority::Background).unwrap();
 scheduler.schedule(CalcNode(11),CalcPriority::Visible).unwrap();
 assert_eq!(scheduler.pop_batch(1).unwrap(),vec![CalcNode(11)]);
}
#[test]
fn scheduler_cancel_does_not_return_stale_work(){
 let mut scheduler=CalculationScheduler::default();
 scheduler.schedule(CalcNode(20),CalcPriority::Edited).unwrap();
 scheduler.cancel(CalcNode(20));
 assert!(scheduler.pop_batch(4).unwrap().is_empty());
}
#[test]
fn dirty_regions_merge_overlapping_cells(){
 let mut regions=DirtyRegionSet::default();
 regions.insert(DirtyRegion{sheet:0,min_row:0,max_row:4,min_column:0,max_column:4});
 regions.insert(DirtyRegion{sheet:0,min_row:3,max_row:7,min_column:3,max_column:7});
 assert_eq!(regions.len(),1);
 assert_eq!(regions.iter().next().unwrap().area(),64);
}
