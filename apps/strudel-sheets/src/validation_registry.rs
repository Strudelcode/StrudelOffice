//! Workbook-scoped validation registry, range expansion and transactional paste checks.
use crate::validation::{ValidationOutcome,ValidationRule};

use crate::workbook::CellCoord;

use std::collections::{BTreeMap,BTreeSet};

pub const MAX_VALIDATION_RANGES:usize=20_000;

pub const MAX_VALIDATION_CELLS:usize=250_000;

pub const MAX_VALIDATION_RULES:usize=10_000;

pub const MAX_VALIDATION_DIAGNOSTICS:usize=10_000;

pub const MAX_PROMPT_BYTES:usize=4_096;

#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub struct CellRange{pub first:CellCoord,pub last:CellCoord}
impl CellRange{
 pub fn normalized(self)->Self{Self{first:CellCoord{row:self.first.row.min(self.last.row),column:self.first.column.min(self.last.column)},last:CellCoord{row:self.first.row.max(self.last.row),column:self.first.column.max(self.last.column)}}}
 pub fn validate(self)->Result<Self,RegistryError>{let r=self.normalized();
if r.first.row==0||r.first.column==0||r.last.row>1_000_000||r.last.column>16_384{return Err(RegistryError::InvalidRange);
}if r.cell_count()>MAX_VALIDATION_CELLS as u64{return Err(RegistryError::ResourceLimit);
}Ok(r)}
 pub fn cell_count(self)->u64{let r=self.normalized();
(r.last.row-r.first.row+1)as u64*(r.last.column-r.first.column+1)as u64}
 pub fn contains(self,cell:CellCoord)->bool{let r=self.normalized();
cell.row>=r.first.row&&cell.row<=r.last.row&&cell.column>=r.first.column&&cell.column<=r.last.column}
 pub fn intersects(self,other:Self)->bool{let a=self.normalized();
let b=other.normalized();
a.first.row<=b.last.row&&b.first.row<=a.last.row&&a.first.column<=b.last.column&&b.first.column<=a.last.column}
 pub fn cells(self)->impl Iterator<Item=CellCoord>{let r=self.normalized();
(r.first.row..=r.last.row).flat_map(move|row|(r.first.column..=r.last.column).map(move|column|CellCoord{row,column}))}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum InvalidAction{Reject,Warn,Allow}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct ValidationPrompt{pub title:String,pub message:String,pub show_input_message:bool}
impl Default for ValidationPrompt{fn default()->Self{Self{title:String::new(),message:String::new(),show_input_message:false}}}
impl ValidationPrompt{pub fn validate(&self)->Result<(),RegistryError>{if self.title.len()>MAX_PROMPT_BYTES||self.message.len()>MAX_PROMPT_BYTES{Err(RegistryError::ResourceLimit)}else{Ok(())}}}
#[derive(Debug,Clone,PartialEq)]pub struct ValidationEntry{pub id:u64,pub sheet_index:usize,pub range:CellRange,pub rule:ValidationRule,pub action:InvalidAction,pub prompt:ValidationPrompt,pub error_title:String,pub error_message:String}
impl ValidationEntry{pub fn validate(&self,sheet_count:usize)->Result<(),RegistryError>{if self.id==0||self.sheet_index>=sheet_count{return Err(RegistryError::InvalidSheet);
}self.range.validate()?;
self.rule.validate_definition().map_err(|_|RegistryError::InvalidRule)?;
self.prompt.validate()?;
if self.error_title.len()>MAX_PROMPT_BYTES||self.error_message.len()>MAX_PROMPT_BYTES{return Err(RegistryError::ResourceLimit);
}Ok(())}}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum RegistryError{InvalidRange,InvalidSheet,InvalidRule,DuplicateId,MissingId,ResourceLimit,OverlapConflict,InvalidPasteShape}
impl std::fmt::Display for RegistryError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidRange=>"validation range is invalid",Self::InvalidSheet=>"validation refers to a missing worksheet",Self::InvalidRule=>"validation rule definition is invalid",Self::DuplicateId=>"validation identifier already exists",Self::MissingId=>"validation entry does not exist",Self::ResourceLimit=>"validation registry resource limit exceeded",Self::OverlapConflict=>"validation ranges overlap in a conflicting way",Self::InvalidPasteShape=>"pasted values do not match the target dimensions"})}}
impl std::error::Error for RegistryError{}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum ValidationDecision{Accept,Reject,Warn,AllowWithWarning}
#[derive(Debug,Clone,PartialEq)]pub struct CellDiagnostic{pub cell:CellCoord,pub entry_id:u64,pub decision:ValidationDecision,pub outcome:ValidationOutcome,pub message:String}
#[derive(Debug,Clone,PartialEq)]pub struct BatchReport{pub checked:usize,pub rejected:usize,pub warned:usize,pub blocked:bool,pub diagnostics:Vec<CellDiagnostic>,pub truncated:bool}
impl BatchReport{fn new()->Self{Self{checked:0,rejected:0,warned:0,blocked:false,diagnostics:Vec::new(),truncated:false}}}
#[derive(Debug,Clone,PartialEq,Default)]pub struct ValidationRegistry{entries:BTreeMap<u64,ValidationEntry>,next_id:u64}
impl ValidationRegistry{
 pub fn len(&self)->usize{self.entries.len()}pub fn is_empty(&self)->bool{self.entries.is_empty()}pub fn entries(&self)->impl Iterator<Item=&ValidationEntry>{self.entries.values()}
 pub fn add(&mut self,mut entry:ValidationEntry,sheet_count:usize)->Result<u64,RegistryError>{entry.validate(sheet_count)?;
if self.entries.len()>=MAX_VALIDATION_RANGES{return Err(RegistryError::ResourceLimit);
}if self.entries.contains_key(&entry.id){return Err(RegistryError::DuplicateId);
}if self.entries.values().any(|old|old.sheet_index==entry.sheet_index&&old.range.intersects(entry.range)){return Err(RegistryError::OverlapConflict);
}self.next_id=self.next_id.max(entry.id.saturating_add(1));
let id=entry.id;
self.entries.insert(id,entry);
Ok(id)}
 pub fn create(&mut self,sheet_index:usize,range:CellRange,rule:ValidationRule,sheet_count:usize)->Result<u64,RegistryError>{let id=self.next_id.max(1);
let entry=ValidationEntry{id,sheet_index,range,rule,action:InvalidAction::Reject,prompt:ValidationPrompt::default(),error_title:"Invalid value".into(),error_message:"The value does not satisfy this cell's validation rule.".into()};
self.add(entry,sheet_count)}
 pub fn get(&self,id:u64)->Option<&ValidationEntry>{self.entries.get(&id)}
 pub fn remove(&mut self,id:u64)->Result<ValidationEntry,RegistryError>{self.entries.remove(&id).ok_or(RegistryError::MissingId)}
 pub fn replace(&mut self,id:u64,mut replacement:ValidationEntry,sheet_count:usize)->Result<(),RegistryError>{if !self.entries.contains_key(&id){return Err(RegistryError::MissingId);
}replacement.id=id;
replacement.validate(sheet_count)?;
if self.entries.values().any(|old|old.id!=id&&old.sheet_index==replacement.sheet_index&&old.range.intersects(replacement.range)){return Err(RegistryError::OverlapConflict);
}self.entries.insert(id,replacement);
Ok(())}
 pub fn find(&self,sheet_index:usize,cell:CellCoord)->Option<&ValidationEntry>{self.entries.values().find(|entry|entry.sheet_index==sheet_index&&entry.range.contains(cell))}
 pub fn for_sheet(&self,sheet_index:usize)->impl Iterator<Item=&ValidationEntry>{self.entries.values().filter(move|entry|entry.sheet_index==sheet_index)}
 pub fn validate_value(&self,sheet_index:usize,cell:CellCoord,value:&str)->Option<CellDiagnostic>{let entry=self.find(sheet_index,cell)?;
let outcome=entry.rule.evaluate(value);
let decision=if outcome.accepted{ValidationDecision::Accept}else{match entry.action{InvalidAction::Reject=>ValidationDecision::Reject,InvalidAction::Warn=>ValidationDecision::Warn,InvalidAction::Allow=>ValidationDecision::AllowWithWarning}};
let message=if outcome.accepted{String::new()}else if entry.error_message.is_empty(){outcome.message.as_ref().map(|m|m.message.clone()).unwrap_or_default()}else{entry.error_message.clone()};
Some(CellDiagnostic{cell,entry_id:entry.id,decision,outcome,message})}
 pub fn validate_range<I>(&self,sheet_index:usize,values:I)->BatchReport where I:IntoIterator<Item=(CellCoord,String)>{let mut report=BatchReport::new();
for(cell,value)in values{if let Some(result)=self.validate_value(sheet_index,cell,&value){report.checked+=1;
match result.decision{ValidationDecision::Reject=>report.rejected+=1,ValidationDecision::Warn|ValidationDecision::AllowWithWarning=>report.warned+=1,ValidationDecision::Accept=>{}}if report.diagnostics.len()<MAX_VALIDATION_DIAGNOSTICS{if result.decision!=ValidationDecision::Accept{report.diagnostics.push(result);
}}else if result.decision!=ValidationDecision::Accept{report.truncated=true;
}}}report}
 pub fn remove_sheet(&mut self,sheet_index:usize){self.entries.retain(|_,entry|entry.sheet_index!=sheet_index);
for entry in self.entries.values_mut(){if entry.sheet_index>sheet_index{entry.sheet_index-=1;
}}}
 pub fn validate_sheets(&self,sheet_count:usize)->Result<(),RegistryError>{if self.entries.values().any(|entry|entry.sheet_index>=sheet_count){Err(RegistryError::InvalidSheet)}else{Ok(())}}
 pub fn shift_rows(&mut self,sheet_index:usize,at:u32,delta:i32)->Result<(),RegistryError>{self.transform_ranges(sheet_index,|range|{let mut range=range;
if delta>0{if range.last.row>=at{range.last.row=range.last.row.saturating_add(delta as u32);
if range.first.row>=at{range.first.row=range.first.row.saturating_add(delta as u32);
}}}else{let amount=delta.unsigned_abs();
if range.first.row>=at{range.first.row=range.first.row.saturating_sub(amount);
range.last.row=range.last.row.saturating_sub(amount);
}else if range.last.row>=at{range.last.row=range.last.row.saturating_sub(amount).max(range.first.row);
}}range})}
 pub fn shift_columns(&mut self,sheet_index:usize,at:u32,delta:i32)->Result<(),RegistryError>{self.transform_ranges(sheet_index,|range|{let mut range=range;
if delta>0{if range.last.column>=at{range.last.column=range.last.column.saturating_add(delta as u32);
if range.first.column>=at{range.first.column=range.first.column.saturating_add(delta as u32);
}}}else{let amount=delta.unsigned_abs();
if range.first.column>=at{range.first.column=range.first.column.saturating_sub(amount);
range.last.column=range.last.column.saturating_sub(amount);
}else if range.last.column>=at{range.last.column=range.last.column.saturating_sub(amount).max(range.first.column);
}}range})}
 fn transform_ranges<F>(&mut self,sheet_index:usize,mut transform:F)->Result<(),RegistryError>where F:FnMut(CellRange)->CellRange{let mut proposed=self.entries.clone();
for entry in proposed.values_mut().filter(|e|e.sheet_index==sheet_index){entry.range=transform(entry.range).validate()?;
}let entries=proposed.values().filter(|e|e.sheet_index==sheet_index).collect::<Vec<_>>();
for i in 0..entries.len(){for j in i+1..entries.len(){if entries[i].range.intersects(entries[j].range){return Err(RegistryError::OverlapConflict);
}}}self.entries=proposed;
Ok(())}
 pub fn validate_paste(&self,sheet_index:usize,top_left:CellCoord,rows:&[Vec<String>],strict:bool)->Result<BatchReport,RegistryError>{if rows.is_empty(){return Ok(BatchReport::new());
}let width=rows[0].len();
if width==0||rows.iter().any(|row|row.len()!=width){return Err(RegistryError::InvalidPasteShape);
}let cells=rows.len().checked_mul(width).ok_or(RegistryError::ResourceLimit)?;
if cells>MAX_VALIDATION_CELLS{return Err(RegistryError::ResourceLimit);
}let mut report=BatchReport::new();
for(r,row)in rows.iter().enumerate(){for(c,value)in row.iter().enumerate(){let cell=CellCoord{row:top_left.row.checked_add(r as u32).ok_or(RegistryError::InvalidRange)?,column:top_left.column.checked_add(c as u32).ok_or(RegistryError::InvalidRange)?};
if let Some(result)=self.validate_value(sheet_index,cell,value){report.checked+=1;
match result.decision{ValidationDecision::Reject=>report.rejected+=1,ValidationDecision::Warn|ValidationDecision::AllowWithWarning=>report.warned+=1,ValidationDecision::Accept=>{}}if result.decision!=ValidationDecision::Accept&&report.diagnostics.len()<MAX_VALIDATION_DIAGNOSTICS{report.diagnostics.push(result);
}}}}report.blocked=strict&&report.rejected>0;
Ok(report)}
 pub fn validate_unique_ids(&self)->Result<(),RegistryError>{let ids=self.entries.keys().copied().collect::<BTreeSet<_>>();
if ids.len()!=self.entries.len(){Err(RegistryError::DuplicateId)}else{Ok(())}}
}
#[cfg(test)]mod tests{
 use super::*;
use crate::validation::{BlankPolicy,NumberConstraint};

 fn rule()->ValidationRule{ValidationRule::WholeNumber{constraint:NumberConstraint::Between,minimum:1,maximum:10,blank:BlankPolicy::Reject}}
 fn range(a:u32,b:u32)->CellRange{CellRange{first:CellCoord{row:a,column:1},last:CellCoord{row:b,column:2}}}
 #[test]fn ranges_normalize_and_enforce_bounds(){assert_eq!(range(5,2).normalized(),range(2,5));
assert_eq!(CellRange{first:CellCoord{row:1,column:1},last:CellCoord{row:1000,column:1000}}.validate(),Err(RegistryError::ResourceLimit));
}
 #[test]fn rejects_overlapping_rules_but_allows_other_sheets(){let mut r=ValidationRegistry::default();
r.add(ValidationEntry{id:1,sheet_index:0,range:range(1,4),rule:rule(),action:InvalidAction::Reject,prompt:Default::default(),error_title:String::new(),error_message:String::new()},2).unwrap();
let mut other=ValidationEntry{id:2,sheet_index:0,range:range(3,5),..r.get(1).unwrap().clone()};
assert_eq!(r.add(other.clone(),2),Err(RegistryError::OverlapConflict));
other.sheet_index=1;
r.add(other,2).unwrap();
}
 #[test]fn validates_cell_and_obeys_reject_warn_allow(){let mut r=ValidationRegistry::default();
let id=r.add(ValidationEntry{id:1,sheet_index:0,range:range(1,2),rule:rule(),action:InvalidAction::Warn,prompt:Default::default(),error_title:String::new(),error_message:String::new()},1).unwrap();
assert_eq!(r.validate_value(0,CellCoord{row:1,column:1},"20").unwrap().decision,ValidationDecision::Warn);
let mut item=r.get(id).unwrap().clone();
item.action=InvalidAction::Allow;
r.replace(id,item,1).unwrap();
assert_eq!(r.validate_value(0,CellCoord{row:1,column:1},"20").unwrap().decision,ValidationDecision::AllowWithWarning);
}
 #[test]fn paste_validation_is_bounded_and_reports_failures(){let mut r=ValidationRegistry::default();
r.add(ValidationEntry{id:1,sheet_index:0,range:range(1,2),rule:rule(),action:InvalidAction::Reject,prompt:Default::default(),error_title:String::new(),error_message:String::new()},1).unwrap();
let report=r.validate_paste(0,CellCoord{row:1,column:1},&vec![vec!["5".into(),"20".into()]],true).unwrap();
assert_eq!(report.checked,2);
assert_eq!(report.rejected,1);
}
 #[test]fn shifting_ranges_is_atomic(){let mut r=ValidationRegistry::default();
r.add(ValidationEntry{id:1,sheet_index:0,range:range(1,2),rule:rule(),action:InvalidAction::Reject,prompt:Default::default(),error_title:String::new(),error_message:String::new()},1).unwrap();
let before=r.clone();
assert!(r.shift_rows(0,1,-1).is_err());
assert_eq!(r,before);
}
 #[test]fn removing_sheet_rebases_remaining_entries(){let mut r=ValidationRegistry::default();
for id in 1..=2{r.add(ValidationEntry{id,sheet_index:id as usize-1,range:range(1,2),rule:rule(),action:InvalidAction::Reject,prompt:Default::default(),error_title:String::new(),error_message:String::new()},2).unwrap();
}r.remove_sheet(0);
assert_eq!(r.get(2).unwrap().sheet_index,0);
}
}
