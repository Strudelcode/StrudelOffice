//! Workbook named-range registry with bounded names and deterministic lookup.
use crate::workbook::CellCoord;

use std::collections::BTreeMap;

pub const MAX_NAMED_RANGES:usize=10_000;

pub const MAX_NAME_BYTES:usize=255;

#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct CellRect{pub start:CellCoord,pub end:CellCoord}
impl CellRect{
 pub fn normalized(self)->Self{Self{start:CellCoord{row:self.start.row.min(self.end.row),column:self.start.column.min(self.end.column)},end:CellCoord{row:self.start.row.max(self.end.row),column:self.start.column.max(self.end.column)}}}
 pub fn validate(self)->Result<Self,NamedRangeError>{let r=self.normalized();
if r.start.row==0||r.start.column==0||r.end.row>1_000_000||r.end.column>16_384{return Err(NamedRangeError::InvalidRange);
}let cells=(r.end.row-r.start.row+1) as u64*(r.end.column-r.start.column+1) as u64;
if cells>10_000{return Err(NamedRangeError::ResourceLimit);
}Ok(r)}
 pub fn contains(self,coordinate:CellCoord)->bool{let r=self.normalized();
coordinate.row>=r.start.row&&coordinate.row<=r.end.row&&coordinate.column>=r.start.column&&coordinate.column<=r.end.column}
 pub fn cell_count(self)->u64{let r=self.normalized();
(r.end.row-r.start.row+1) as u64*(r.end.column-r.start.column+1) as u64}
}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct NamedRange{pub name:String,pub sheet_index:usize,pub range:CellRect,pub comment:String}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum NamedRangeError{InvalidName,InvalidRange,ResourceLimit,DuplicateName,MissingName,InvalidSheet}
impl std::fmt::Display for NamedRangeError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidName=>"named range name is invalid",Self::InvalidRange=>"named range coordinates are invalid",Self::ResourceLimit=>"named range exceeds configured limits",Self::DuplicateName=>"named range already exists",Self::MissingName=>"named range does not exist",Self::InvalidSheet=>"named range worksheet index is invalid"})}}
impl std::error::Error for NamedRangeError{}
fn normalize_name(name:&str)->Result<String,NamedRangeError>{let name=name.trim();
if name.is_empty()||name.len()>MAX_NAME_BYTES||!name.chars().next().is_some_and(|c|c.is_alphabetic()||c=='_')||name.chars().any(|c|!(c.is_alphanumeric()||c=='_'||c=='.')){return Err(NamedRangeError::InvalidName);
}if name.parse::<f64>().is_ok(){return Err(NamedRangeError::InvalidName);
}let split=name.bytes().position(|byte|byte.is_ascii_digit());
if split.is_some_and(|index|index>0&&name[..index].bytes().all(|byte|byte.is_ascii_alphabetic())&&name[index..].bytes().all(|byte|byte.is_ascii_digit())){return Err(NamedRangeError::InvalidName);
}Ok(name.to_ascii_uppercase())}
#[derive(Debug,Clone,PartialEq,Eq,Default)]pub struct NamedRangeRegistry{entries:BTreeMap<String,NamedRange>}
impl NamedRangeRegistry{
 pub fn len(&self)->usize{self.entries.len()}pub fn is_empty(&self)->bool{self.entries.is_empty()}
 pub fn add(&mut self,range:NamedRange,sheet_count:usize)->Result<(),NamedRangeError>{let key=normalize_name(&range.name)?;
if range.sheet_index>=sheet_count{return Err(NamedRangeError::InvalidSheet);
}let normalized=range.range.validate()?;
if self.entries.contains_key(&key){return Err(NamedRangeError::DuplicateName);
}if self.entries.len()>=MAX_NAMED_RANGES{return Err(NamedRangeError::ResourceLimit);
}if range.comment.len()>4096{return Err(NamedRangeError::ResourceLimit);
}self.entries.insert(key,NamedRange{range:normalized,..range});
Ok(())}
 pub fn get(&self,name:&str)->Option<&NamedRange>{normalize_name(name).ok().and_then(|key|self.entries.get(&key))}
 pub fn remove(&mut self,name:&str)->Result<NamedRange,NamedRangeError>{let key=normalize_name(name)?;
self.entries.remove(&key).ok_or(NamedRangeError::MissingName)}
 pub fn rename(&mut self,old:&str,new:&str)->Result<(),NamedRangeError>{let old_key=normalize_name(old)?;
let new_key=normalize_name(new)?;
if old_key==new_key{return Ok(());
}if self.entries.contains_key(&new_key){return Err(NamedRangeError::DuplicateName);
}let mut item=self.entries.remove(&old_key).ok_or(NamedRangeError::MissingName)?;
item.name=new.trim().into();
self.entries.insert(new_key,item);
Ok(())}
 pub fn iter(&self)->impl Iterator<Item=&NamedRange>{self.entries.values()}
 pub fn for_sheet(&self,sheet_index:usize)->impl Iterator<Item=&NamedRange>{self.entries.values().filter(move|entry|entry.sheet_index==sheet_index)}
 pub fn validate_sheets(&self,sheet_count:usize)->Result<(),NamedRangeError>{if self.entries.values().any(|entry|entry.sheet_index>=sheet_count){Err(NamedRangeError::InvalidSheet)}else{Ok(())}}
 pub fn resolve_a1(&self,name:&str)->Result<(usize,String,String),NamedRangeError>{let item=self.get(name).ok_or(NamedRangeError::MissingName)?;
Ok((item.sheet_index,address(item.range.start),address(item.range.end)))}
}
fn address(coordinate:CellCoord)->String{format!("{}
{}",column_label(coordinate.column),coordinate.row)}
fn column_label(mut column:u32)->String{let mut result=String::new();
while column>0{let remainder=((column-1)%26) as u8;
result.insert(0,char::from(b'A'+remainder));
column=(column-1)/26;
}result}
#[cfg(test)]mod tests{
 use super::*;
fn item(name:&str)->NamedRange{NamedRange{name:name.into(),sheet_index:0,range:CellRect{start:CellCoord{row:5,column:3},end:CellCoord{row:1,column:1}},comment:String::new()}}
 #[test]fn normalizes_reversed_ranges_and_resolves_addresses(){let mut registry=NamedRangeRegistry::default();
registry.add(item("Sales"),1).unwrap();
assert_eq!(registry.resolve_a1("sales").unwrap(),(0,"A1".into(),"C5".into()));
}
 #[test]fn name_lookup_is_case_insensitive(){let mut registry=NamedRangeRegistry::default();
registry.add(item("Revenue_Total"),1).unwrap();
assert!(registry.get("revenue_total").is_some());
}
 #[test]fn rejects_invalid_names_and_numeric_names(){let mut registry=NamedRangeRegistry::default();
assert_eq!(registry.add(item("1name"),1),Err(NamedRangeError::InvalidName));
assert_eq!(registry.add(item("A1"),1),Err(NamedRangeError::InvalidName));
}
 #[test]fn rejects_duplicate_names_case_insensitively(){let mut registry=NamedRangeRegistry::default();
registry.add(item("RangeA"),1).unwrap();
assert_eq!(registry.add(item("rangea"),1),Err(NamedRangeError::DuplicateName));
}
 #[test]fn enforces_sheet_index_and_range_limits(){let mut registry=NamedRangeRegistry::default();
assert_eq!(registry.add(NamedRange{sheet_index:1,..item("x")},1),Err(NamedRangeError::InvalidSheet));
assert_eq!(CellRect{start:CellCoord{row:1,column:1},end:CellCoord{row:100,column:100}}.validate(),Err(NamedRangeError::ResourceLimit));
}
 #[test]fn rename_is_atomic_and_rejects_collisions(){let mut registry=NamedRangeRegistry::default();
registry.add(item("First"),1).unwrap();
registry.add(item("Second"),1).unwrap();
assert_eq!(registry.rename("First","Second"),Err(NamedRangeError::DuplicateName));
assert!(registry.get("First").is_some());
registry.rename("First","Third").unwrap();
assert!(registry.get("Third").is_some());
}
 #[test]fn removing_unknown_name_returns_an_error(){assert_eq!(NamedRangeRegistry::default().remove("Missing"),Err(NamedRangeError::MissingName));
}
}
