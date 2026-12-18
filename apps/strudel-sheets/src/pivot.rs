//! Bounded pivot-table aggregation over immutable table snapshots.
use crate::table::{FilterValue,TableSnapshot};
use std::collections::{BTreeMap,BTreeSet};
pub const MAX_PIVOT_ROWS:usize=10_000;
pub const MAX_PIVOT_COLUMNS:usize=256;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum PivotAggregation{Sum,Count,Average,Minimum,Maximum,Product}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum PivotValueDisplay{Raw,PercentOfRow,PercentOfColumn,PercentOfGrandTotal}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct PivotConfig{pub row_field:usize,pub column_field:Option<usize>,pub value_field:usize,pub aggregation:PivotAggregation,pub row_totals:bool,pub column_totals:bool}
#[derive(Debug,Clone,PartialEq)]pub struct PivotCell{pub value:Option<f64>,pub count:usize}
#[derive(Debug,Clone,PartialEq)]pub struct PivotTable{pub row_labels:Vec<String>,pub column_labels:Vec<String>,pub cells:Vec<Vec<PivotCell>>,pub row_totals:Vec<PivotCell>,pub column_totals:Vec<PivotCell>,pub grand_total:PivotCell}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum PivotError{InvalidField,TooManyGroups,InvalidValue}
impl std::fmt::Display for PivotError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidField=>"pivot field index is invalid",Self::TooManyGroups=>"pivot table exceeds the group limit",Self::InvalidValue=>"pivot table contains a non-finite numeric value"})}}
impl std::error::Error for PivotError{}
#[derive(Debug,Clone,Copy)]struct Accumulator{sum:f64,count:usize,min:f64,max:f64,product:f64}
impl Default for Accumulator{fn default()->Self{Self{sum:0.0,count:0,min:f64::INFINITY,max:f64::NEG_INFINITY,product:1.0}}}
impl Accumulator{
 fn add(&mut self,value:f64)->Result<(),PivotError>{if !value.is_finite(){return Err(PivotError::InvalidValue);}self.sum+=value;self.count+=1;self.min=self.min.min(value);self.max=self.max.max(value);self.product*=value;if !self.sum.is_finite()||!self.product.is_finite(){return Err(PivotError::InvalidValue);}Ok(())}
 fn finish(self,aggregation:PivotAggregation)->PivotCell{let value=if self.count==0{None}else{Some(match aggregation{PivotAggregation::Sum=>self.sum,PivotAggregation::Count=>self.count as f64,PivotAggregation::Average=>self.sum/self.count as f64,PivotAggregation::Minimum=>self.min,PivotAggregation::Maximum=>self.max,PivotAggregation::Product=>self.product})};PivotCell{value,count:self.count}}
}
fn label(value:&FilterValue)->String{match value{FilterValue::Blank=>"(blank)".into(),FilterValue::Number(number)=>number.to_string(),FilterValue::Text(text)=>text.clone()}}
fn numeric(value:&FilterValue)->Result<Option<f64>,PivotError>{match value{FilterValue::Blank|FilterValue::Text(_)=>Ok(None),FilterValue::Number(value)if value.is_finite()=>Ok(Some(*value)),FilterValue::Number(_)=>Err(PivotError::InvalidValue)}}
impl PivotTable{
 pub fn build(source:&TableSnapshot,config:&PivotConfig)->Result<Self,PivotError>{
  if config.row_field>=source.headers.len()||config.value_field>=source.headers.len()||config.column_field.is_some_and(|field|field>=source.headers.len()){return Err(PivotError::InvalidField);}
  let mut rows=BTreeSet::new();let mut columns=BTreeSet::new();
  for row in &source.rows{rows.insert(label(&row.values[config.row_field]));if let Some(field)=config.column_field{columns.insert(label(&row.values[field]));}}
  if rows.len()>MAX_PIVOT_ROWS||columns.len()>MAX_PIVOT_COLUMNS{return Err(PivotError::TooManyGroups);}
  let row_labels=rows.into_iter().collect::<Vec<_>>();let column_labels=if config.column_field.is_some(){columns.into_iter().collect::<Vec<_>>()}else{vec!["Total".into()]};
  let row_index=row_labels.iter().enumerate().map(|(index,value)|(value.clone(),index)).collect::<BTreeMap<_,_>>();
  let column_index=column_labels.iter().enumerate().map(|(index,value)|(value.clone(),index)).collect::<BTreeMap<_,_>>();
  let mut accumulators=vec![vec![Accumulator::default();column_labels.len()];row_labels.len()];
  let mut row_acc=vec![Accumulator::default();row_labels.len()];let mut col_acc=vec![Accumulator::default();column_labels.len()];let mut grand=Accumulator::default();
  for row in &source.rows{
   let row_key=label(&row.values[config.row_field]);let r=row_index[&row_key];
   let column_key=config.column_field.map(|field|label(&row.values[field])).unwrap_or_else(||"Total".into());let c=column_index[&column_key];
   if let Some(value)=numeric(&row.values[config.value_field])?{accumulators[r][c].add(value)?;row_acc[r].add(value)?;col_acc[c].add(value)?;grand.add(value)?;}
   else if config.aggregation==PivotAggregation::Count&&!matches!(row.values[config.value_field],FilterValue::Blank){accumulators[r][c].count+=1;row_acc[r].count+=1;col_acc[c].count+=1;grand.count+=1;}
  }
  let cells=accumulators.into_iter().map(|row|row.into_iter().map(|cell|cell.finish(config.aggregation)).collect()).collect();
  let row_totals=if config.row_totals{row_acc.into_iter().map(|cell|cell.finish(config.aggregation)).collect()}else{Vec::new()};let column_totals=if config.column_totals{col_acc.into_iter().map(|cell|cell.finish(config.aggregation)).collect()}else{Vec::new()};
  Ok(Self{row_labels,column_labels,cells,row_totals,column_totals,grand_total:grand.finish(config.aggregation)})
 }
 pub fn value(&self,row:usize,column:usize)->Option<f64>{self.cells.get(row)?.get(column)?.value}
 pub fn displayed_value(&self,row:usize,column:usize,display:PivotValueDisplay)->Option<f64>{
  let value=self.value(row,column)?;
  let denominator=match display{
   PivotValueDisplay::Raw=>return Some(value),
   PivotValueDisplay::PercentOfRow=>self.cells.get(row)?.iter().filter_map(|cell|cell.value).sum::<f64>(),
   PivotValueDisplay::PercentOfColumn=>self.cells.iter().filter_map(|cells|cells.get(column).and_then(|cell|cell.value)).sum::<f64>(),
   PivotValueDisplay::PercentOfGrandTotal=>self.cells.iter().flat_map(|cells|cells.iter()).filter_map(|cell|cell.value).sum::<f64>(),
  };
  if !denominator.is_finite()||denominator==0.0{return None;}
  let ratio=value/denominator;
  ratio.is_finite().then_some(ratio)
 }
 pub fn row_count(&self)->usize{self.row_labels.len()}
 pub fn column_count(&self)->usize{self.column_labels.len()}
}
#[cfg(test)]mod tests{
 use super::*;fn source()->TableSnapshot{TableSnapshot{headers:vec!["Region".into(),"Product".into(),"Sales".into()],rows:vec![
  vec![FilterValue::Text("North".into()),FilterValue::Text("A".into()),FilterValue::Number(10.0)],
  vec![FilterValue::Text("North".into()),FilterValue::Text("B".into()),FilterValue::Number(20.0)],
  vec![FilterValue::Text("South".into()),FilterValue::Text("A".into()),FilterValue::Number(5.0)],
  vec![FilterValue::Text("South".into()),FilterValue::Text("B".into()),FilterValue::Number(15.0)],
 ].into_iter().enumerate().map(|(i,values)|crate::table::TableRow{source_row:i as u32+2,values}).collect()}}
 fn config()->PivotConfig{PivotConfig{row_field:0,column_field:Some(1),value_field:2,aggregation:PivotAggregation::Sum,row_totals:true,column_totals:true}}
 #[test]fn groups_rows_and_columns_and_calculates_grand_total(){let pivot=PivotTable::build(&source(),&config()).unwrap();assert_eq!(pivot.row_count(),2);assert_eq!(pivot.column_count(),2);assert_eq!(pivot.grand_total.value,Some(50.0));}
 #[test]fn calculates_row_and_column_totals(){let pivot=PivotTable::build(&source(),&config()).unwrap();assert_eq!(pivot.row_totals[0].value,Some(30.0));assert_eq!(pivot.column_totals[0].value,Some(15.0));}
 #[test]fn supports_average_minimum_maximum_count_and_product(){for aggregation in [PivotAggregation::Average,PivotAggregation::Minimum,PivotAggregation::Maximum,PivotAggregation::Count,PivotAggregation::Product]{let pivot=PivotTable::build(&source(),&PivotConfig{aggregation,..config()}).unwrap();assert!(pivot.grand_total.value.is_some());}}
 #[test]fn single_dimension_pivot_uses_one_total_column(){let pivot=PivotTable::build(&source(),&PivotConfig{column_field:None,..config()}).unwrap();assert_eq!(pivot.column_count(),1);assert_eq!(pivot.grand_total.value,Some(50.0));}
 #[test]fn computes_percentage_of_row_column_and_grand_total(){let pivot=PivotTable::build(&source(),&config()).unwrap();assert_eq!(pivot.displayed_value(0,0,PivotValueDisplay::PercentOfRow),Some(1.0/3.0));assert_eq!(pivot.displayed_value(0,0,PivotValueDisplay::PercentOfColumn),Some(2.0/3.0));assert_eq!(pivot.displayed_value(0,0,PivotValueDisplay::PercentOfGrandTotal),Some(0.2));}
 #[test]fn percentage_display_handles_zero_totals_without_nan(){let mut data=source();for row in &mut data.rows{row.values[2]=FilterValue::Number(0.0);}let pivot=PivotTable::build(&data,&config()).unwrap();assert_eq!(pivot.displayed_value(0,0,PivotValueDisplay::PercentOfGrandTotal),None);}
 #[test]fn rejects_invalid_field_indices(){assert_eq!(PivotTable::build(&source(),&PivotConfig{row_field:9,..config()}),Err(PivotError::InvalidField));}
 #[test]fn blank_values_do_not_contribute_to_numeric_sums(){let mut data=source();data.rows[0].values[2]=FilterValue::Blank;let pivot=PivotTable::build(&data,&config()).unwrap();assert_eq!(pivot.grand_total.value,Some(40.0));}
}
