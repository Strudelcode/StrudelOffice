//! Local workbook protection and permission policy.
//!
//! Protection is an editing guard, not encryption. It never stores passwords or
//! pretends to secure the workbook bytes against a user who can edit the file.
use crate::workbook::CellCoord;

use std::collections::{BTreeMap,BTreeSet};
use serde::{Deserialize, Serialize};

pub const MAX_PROTECTED_RANGES:usize=20_000;

pub const MAX_PROTECTION_GRANTS:usize=10_000;

pub const MAX_PRINCIPAL_BYTES:usize=256;

pub const MAX_AUDIT_EVENTS:usize=50_000;
pub const MAX_UNLOCKED_CELLS:usize=250_000;

#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]
pub enum AccessLevel{Viewer,Commenter,Editor,Owner}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
pub enum WorkbookAction{Read,EditValues,EditFormulas,FormatCells,FormatRows,FormatColumns,InsertRows,DeleteRows,InsertColumns,DeleteColumns,Sort,Filter,EditObjects,InsertSheets,DeleteSheets,RenameSheets,ManageProtection,Export,Comment}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
pub enum ProtectionScope{Workbook,Worksheet(usize)}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
pub enum RangeMode{Locked,Unlocked}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
pub struct ProtectionFlags{
 pub select_locked:bool,pub select_unlocked:bool,pub format_cells:bool,pub format_rows:bool,pub format_columns:bool,
 pub insert_rows:bool,pub insert_columns:bool,pub delete_rows:bool,pub delete_columns:bool,
 pub sort:bool,pub filter:bool,pub edit_objects:bool,pub insert_hyperlinks:bool,pub use_pivot_tables:bool,
}
impl Default for ProtectionFlags{fn default()->Self{Self{select_locked:true,select_unlocked:true,format_cells:false,format_rows:false,format_columns:false,insert_rows:false,insert_columns:false,delete_rows:false,delete_columns:false,sort:false,filter:false,edit_objects:false,insert_hyperlinks:false,use_pivot_tables:false}}}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
pub struct SheetProtection{pub enabled:bool,pub flags:ProtectionFlags,pub locked_by_default:bool,pub revision:u64}
impl Default for SheetProtection{fn default()->Self{Self{enabled:false,flags:ProtectionFlags::default(),locked_by_default:true,revision:0}}}
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]
#[serde(transparent)]
pub struct ProtectedRangeId(pub u64);

#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
pub struct CellRange{pub first:CellCoord,pub last:CellCoord}
impl CellRange{
 pub fn normalized(self)->Self{Self{first:CellCoord{row:self.first.row.min(self.last.row),column:self.first.column.min(self.last.column)},last:CellCoord{row:self.first.row.max(self.last.row),column:self.first.column.max(self.last.column)}}}
 pub fn contains(self,cell:CellCoord)->bool{let r=self.normalized();
cell.row>=r.first.row&&cell.row<=r.last.row&&cell.column>=r.first.column&&cell.column<=r.last.column}
 pub fn validate(self)->Result<Self,ProtectionError>{let r=self.normalized();
if r.first.row==0||r.first.column==0||r.last.row>1_000_000||r.last.column>16_384{return Err(ProtectionError::InvalidRange);
}let cells=(r.last.row-r.first.row+1)as u64*(r.last.column-r.first.column+1)as u64;
if cells>250_000{return Err(ProtectionError::ResourceLimit);
}Ok(r)}
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
pub struct EditableRange{pub id:ProtectedRangeId,pub sheet_index:usize,pub range:CellRange,pub principals:BTreeSet<String>,pub description:String}
impl EditableRange{pub fn allows(&self,principal:&str)->bool{self.principals.contains(principal)}}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
pub struct PrincipalGrant{pub principal:String,pub level:AccessLevel,pub can_export:bool,pub can_manage_protection:bool}
impl PrincipalGrant{pub fn validate(&self)->Result<(),ProtectionError>{if self.principal.trim().is_empty()||self.principal.len()>MAX_PRINCIPAL_BYTES{return Err(ProtectionError::InvalidPrincipal);
}Ok(())}}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
pub struct ProtectionRequest{pub principal:String,pub sheet_index:usize,pub action:WorkbookAction,pub cells:Vec<CellCoord>}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
pub struct ProtectionDecision{pub allowed:bool,pub reason:Option<String>,pub scope:ProtectionScope}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
pub struct ProtectionAuditEvent{pub principal:String,pub sheet_index:usize,pub action:WorkbookAction,pub affected_cells:usize,pub allowed:bool,pub revision:u64}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
pub enum ProtectionError{InvalidPrincipal,InvalidRange,InvalidSheet,InvalidGrant,DuplicateRange,MissingRange,ResourceLimit,PermissionDenied,ProtectedCell,OperationDisabled}
impl std::fmt::Display for ProtectionError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidPrincipal=>"principal identifier is invalid",Self::InvalidRange=>"protected cell range is invalid",Self::InvalidSheet=>"worksheet index is invalid",Self::InvalidGrant=>"principal grant is invalid",Self::DuplicateRange=>"protected range identifier already exists",Self::MissingRange=>"protected range does not exist",Self::ResourceLimit=>"protection registry resource limit exceeded",Self::PermissionDenied=>"principal does not have permission for this action",Self::ProtectedCell=>"one or more selected cells are locked",Self::OperationDisabled=>"worksheet protection disables this operation"})}}
impl std::error::Error for ProtectionError{}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize,Default)]
#[serde(default)]
pub struct ProtectionManager{
 workbook_protected:bool,
 grants:BTreeMap<String,PrincipalGrant>,
 sheets:BTreeMap<usize,SheetProtection>,
 editable_ranges:BTreeMap<ProtectedRangeId,EditableRange>,
 unlocked_cells:BTreeSet<(usize,CellCoord)>,
 next_range_id:u64,
 revision:u64,
 audit:Vec<ProtectionAuditEvent>,
}
impl ProtectionManager{
 pub fn bootstrap_owner(&mut self, principal: impl Into<String>) -> Result<(),ProtectionError> {
  if !self.grants.is_empty() { return Err(ProtectionError::PermissionDenied); }
  let grant=PrincipalGrant{principal:principal.into(),level:AccessLevel::Owner,can_export:true,can_manage_protection:true};
  grant.validate()?;
  self.grants.insert(grant.principal.clone(),grant);
  self.bump();
  Ok(())
 }
 pub fn validate(&self,sheet_count:usize)->Result<(),ProtectionError>{
  if self.grants.len()>MAX_PROTECTION_GRANTS || self.sheets.len()>sheet_count
   || self.editable_ranges.len()>MAX_PROTECTED_RANGES || self.unlocked_cells.len()>MAX_UNLOCKED_CELLS
   || self.audit.len()>MAX_AUDIT_EVENTS { return Err(ProtectionError::ResourceLimit); }
  for (principal,grant) in &self.grants {
   grant.validate()?;
   if principal!=&grant.principal { return Err(ProtectionError::InvalidGrant); }
  }
  if self.sheets.keys().any(|index|*index>=sheet_count) { return Err(ProtectionError::InvalidSheet); }
  for (id,range) in &self.editable_ranges {
   if *id!=range.id || range.sheet_index>=sheet_count { return Err(ProtectionError::InvalidRange); }
   range.range.validate()?;
   if range.description.len()>4096 || range.principals.len()>MAX_PROTECTION_GRANTS
    || range.principals.iter().any(|name|name.trim().is_empty()||name.len()>MAX_PRINCIPAL_BYTES) {
    return Err(ProtectionError::ResourceLimit);
   }
  }
  if !self.editable_ranges.is_empty()
   && self.next_range_id<=self.editable_ranges.keys().map(|id|id.0).max().unwrap_or(0) {
   return Err(ProtectionError::InvalidRange);
  }
  if self.unlocked_cells.iter().any(|(sheet,cell)|*sheet>=sheet_count||cell.row==0||cell.row>1_000_000||cell.column==0||cell.column>16_384) {
   return Err(ProtectionError::InvalidRange);
  }
  if self.audit.iter().any(|event|event.sheet_index>=sheet_count||event.principal.trim().is_empty()||event.principal.len()>MAX_PRINCIPAL_BYTES||event.affected_cells>250_000) {
   return Err(ProtectionError::InvalidPrincipal);
  }
  Ok(())
 }
 pub fn estimated_heap_bytes(&self)->usize{
  let mut bytes=std::mem::size_of::<Self>()
   .saturating_add(self.grants.len().saturating_mul(std::mem::size_of::<(String,PrincipalGrant)>()))
   .saturating_add(self.sheets.len().saturating_mul(std::mem::size_of::<(usize,SheetProtection)>()))
   .saturating_add(self.editable_ranges.len().saturating_mul(std::mem::size_of::<(ProtectedRangeId,EditableRange)>()))
   .saturating_add(self.unlocked_cells.len().saturating_mul(std::mem::size_of::<(usize,CellCoord)>()))
   .saturating_add(self.audit.len().saturating_mul(std::mem::size_of::<ProtectionAuditEvent>()));
  for (name,grant) in &self.grants { bytes=bytes.saturating_add(name.capacity()).saturating_add(grant.principal.capacity()); }
  for range in self.editable_ranges.values() {
   bytes=bytes.saturating_add(range.description.capacity())
    .saturating_add(range.principals.iter().map(String::capacity).sum::<usize>());
  }
  for event in &self.audit { bytes=bytes.saturating_add(event.principal.capacity()); }
  bytes
 }
 pub fn revision(&self)->u64{self.revision}
 pub fn is_workbook_protected(&self)->bool{self.workbook_protected}
 pub fn grants(&self)->impl Iterator<Item=&PrincipalGrant>{self.grants.values()}
 pub fn is_cell_unlocked(&self,sheet:usize,cell:CellCoord)->bool{self.cell_is_unlocked(sheet,cell)}
 pub fn sheet_policy(&self,index:usize)->SheetProtection{self.sheets.get(&index).cloned().unwrap_or_default()}
 pub fn audit_events(&self)->&[ProtectionAuditEvent]{&self.audit}
 pub fn set_workbook_protected(&mut self,enabled:bool,principal:&str)->Result<(),ProtectionError>{self.require_owner(principal)?;
self.workbook_protected=enabled;
self.bump();
Ok(())}
 pub fn grant(&mut self,grant:PrincipalGrant,actor:&str)->Result<(),ProtectionError>{self.require_owner(actor)?;
grant.validate()?;
if self.grants.len()>=MAX_PROTECTION_GRANTS&&!self.grants.contains_key(&grant.principal){return Err(ProtectionError::ResourceLimit);
}self.grants.insert(grant.principal.clone(),grant);
self.bump();
Ok(())}
 pub fn revoke(&mut self,principal:&str,actor:&str)->Result<PrincipalGrant,ProtectionError>{self.require_owner(actor)?;
let removed=self.grants.remove(principal).ok_or(ProtectionError::InvalidGrant)?;
self.bump();
Ok(removed)}
 pub fn grant_for(&self,principal:&str)->Option<&PrincipalGrant>{self.grants.get(principal)}
 pub fn configure_sheet(&mut self,index:usize,mut policy:SheetProtection,actor:&str)->Result<(),ProtectionError>{self.require_protection_manager(actor)?;
policy.revision=self.revision.saturating_add(1);
self.sheets.insert(index,policy);
self.bump();
Ok(())}
 pub fn set_cell_locked(&mut self,sheet:usize,cell:CellCoord,locked:bool,actor:&str)->Result<(),ProtectionError>{self.require_protection_manager(actor)?;
if cell.row==0||cell.column==0{return Err(ProtectionError::InvalidRange);
}if locked{self.unlocked_cells.remove(&(sheet,cell));
}else{if !self.unlocked_cells.contains(&(sheet,cell))&&self.unlocked_cells.len()>=MAX_UNLOCKED_CELLS{return Err(ProtectionError::ResourceLimit);}self.unlocked_cells.insert((sheet,cell));
}self.bump();
Ok(())}
 pub fn add_editable_range(&mut self,sheet_index:usize,range:CellRange,principals:BTreeSet<String>,description:String,actor:&str)->Result<ProtectedRangeId,ProtectionError>{self.require_protection_manager(actor)?;
let range=range.validate()?;
if principals.iter().any(|p|p.trim().is_empty()||p.len()>MAX_PRINCIPAL_BYTES)||description.len()>4096{return Err(ProtectionError::InvalidPrincipal);
}if self.editable_ranges.len()>=MAX_PROTECTED_RANGES{return Err(ProtectionError::ResourceLimit);
}let id=ProtectedRangeId(self.next_range_id.max(1));
self.next_range_id=id.0.checked_add(1).ok_or(ProtectionError::ResourceLimit)?;
self.editable_ranges.insert(id,EditableRange{id,sheet_index,range,principals,description});
self.bump();
Ok(id)}
 pub fn remove_editable_range(&mut self,id:ProtectedRangeId,actor:&str)->Result<EditableRange,ProtectionError>{self.require_protection_manager(actor)?;
let range=self.editable_ranges.remove(&id).ok_or(ProtectionError::MissingRange)?;
self.bump();
Ok(range)}
 pub fn editable_ranges(&self,sheet:usize)->impl Iterator<Item=&EditableRange>{self.editable_ranges.values().filter(move|r|r.sheet_index==sheet)}
 fn require_owner(&self,principal:&str)->Result<(),ProtectionError>{if self.grants.get(principal).is_some_and(|g|g.level==AccessLevel::Owner){Ok(())}else{Err(ProtectionError::PermissionDenied)}}
 fn require_protection_manager(&self,principal:&str)->Result<(),ProtectionError>{if self.grants.get(principal).is_some_and(|g|g.level==AccessLevel::Owner||g.can_manage_protection){Ok(())}else{Err(ProtectionError::PermissionDenied)}}
 fn level_allows(&self,principal:&str,action:WorkbookAction)->bool{let grant=self.grants.get(principal);
match action{WorkbookAction::Read=>true,WorkbookAction::Export=>grant.is_some_and(|g|g.can_export||g.level==AccessLevel::Owner),WorkbookAction::ManageProtection=>grant.is_some_and(|g|g.can_manage_protection||g.level==AccessLevel::Owner),WorkbookAction::Comment=>grant.is_some_and(|g|g.level>=AccessLevel::Commenter),_=>grant.is_some_and(|g|g.level>=AccessLevel::Editor)}}
 fn cell_is_unlocked(&self,sheet:usize,cell:CellCoord)->bool{self.unlocked_cells.contains(&(sheet,cell))}
 fn editable_range_allows(&self,sheet:usize,cell:CellCoord,principal:&str)->bool{self.editable_ranges.values().any(|range|range.sheet_index==sheet&&range.range.contains(cell)&&range.allows(principal))}
 pub fn authorize(&mut self,request:&ProtectionRequest)->ProtectionDecision{
  let scope=ProtectionScope::Worksheet(request.sheet_index);

  let mut decision=ProtectionDecision{allowed:false,reason:None,scope};

  if request.principal.trim().is_empty()||request.principal.len()>MAX_PRINCIPAL_BYTES{decision.reason=Some(ProtectionError::InvalidPrincipal.to_string());
return self.record(request,decision);
}
  if !self.level_allows(&request.principal,request.action){decision.reason=Some(ProtectionError::PermissionDenied.to_string());
return self.record(request,decision);
}
  if request.action==WorkbookAction::Read||request.action==WorkbookAction::Comment||request.action==WorkbookAction::Export||request.action==WorkbookAction::ManageProtection{decision.allowed=true;
return self.record(request,decision);
}
  if self.workbook_protected&&matches!(request.action,WorkbookAction::InsertSheets|WorkbookAction::DeleteSheets|WorkbookAction::RenameSheets){decision.reason=Some(ProtectionError::OperationDisabled.to_string());
return self.record(request,decision);
}
  let policy=self.sheet_policy(request.sheet_index);

  if !policy.enabled{decision.allowed=true;
return self.record(request,decision);
}
  let flag_allowed=match request.action{WorkbookAction::FormatCells=>policy.flags.format_cells,WorkbookAction::FormatRows=>policy.flags.format_rows,WorkbookAction::FormatColumns=>policy.flags.format_columns,WorkbookAction::InsertRows=>policy.flags.insert_rows,WorkbookAction::DeleteRows=>policy.flags.delete_rows,WorkbookAction::InsertColumns=>policy.flags.insert_columns,WorkbookAction::DeleteColumns=>policy.flags.delete_columns,WorkbookAction::Sort=>policy.flags.sort,WorkbookAction::Filter=>policy.flags.filter,WorkbookAction::EditObjects=>policy.flags.edit_objects,WorkbookAction::InsertSheets=>!self.workbook_protected,WorkbookAction::DeleteSheets|WorkbookAction::RenameSheets=>!self.workbook_protected,_=>true};

  if !flag_allowed{decision.reason=Some(ProtectionError::OperationDisabled.to_string());
return self.record(request,decision);
}
  if request.cells.iter().any(|cell|cell.row==0||cell.column==0){decision.reason=Some(ProtectionError::InvalidRange.to_string());
return self.record(request,decision);
}
  if !request.cells.is_empty()&&request.cells.iter().any(|cell|{let unlocked=self.cell_is_unlocked(request.sheet_index,*cell);
let exception=self.editable_range_allows(request.sheet_index,*cell,&request.principal);
!unlocked&&!exception&&policy.locked_by_default}){decision.reason=Some(ProtectionError::ProtectedCell.to_string());
return self.record(request,decision);
}
  decision.allowed=true;
self.record(request,decision)
 }
 pub fn authorize_batch(&mut self,requests:&[ProtectionRequest])->Result<Vec<ProtectionDecision>,ProtectionError>{if requests.len()>MAX_AUDIT_EVENTS{return Err(ProtectionError::ResourceLimit);
}let mut decisions=Vec::with_capacity(requests.len());
for request in requests{let decision=self.authorize(request);
if !decision.allowed{return Err(if decision.reason.as_deref()==Some(ProtectionError::ProtectedCell.to_string().as_str()){ProtectionError::ProtectedCell}else{ProtectionError::PermissionDenied});
}decisions.push(decision);
}Ok(decisions)}
 fn record(&mut self,request:&ProtectionRequest,decision:ProtectionDecision)->ProtectionDecision{if self.audit.len()>=MAX_AUDIT_EVENTS{self.audit.remove(0);
}self.audit.push(ProtectionAuditEvent{principal:request.principal.clone(),sheet_index:request.sheet_index,action:request.action,affected_cells:request.cells.len(),allowed:decision.allowed,revision:self.revision});
decision}
 fn bump(&mut self){self.revision=self.revision.saturating_add(1);
}
}
#[cfg(test)]mod tests{
 use super::*;

 fn manager()->ProtectionManager{let mut p=ProtectionManager::default();
p.grant(PrincipalGrant{principal:"owner".into(),level:AccessLevel::Owner,can_export:true,can_manage_protection:true},"owner").unwrap_err();
p.grants.insert("owner".into(),PrincipalGrant{principal:"owner".into(),level:AccessLevel::Owner,can_export:true,can_manage_protection:true});
p.grants.insert("editor".into(),PrincipalGrant{principal:"editor".into(),level:AccessLevel::Editor,can_export:false,can_manage_protection:false});
p}
 fn request(principal:&str,action:WorkbookAction)->ProtectionRequest{ProtectionRequest{principal:principal.into(),sheet_index:0,action,cells:vec![CellCoord{row:1,column:1}]}}
 #[test]fn unprotected_sheets_allow_editor_actions(){let mut p=manager();
assert!(p.authorize(&request("editor",WorkbookAction::EditValues)).allowed);
}
 #[test]fn protected_sheets_reject_locked_cells_and_allow_unlocked_cells(){let mut p=manager();
p.configure_sheet(0,SheetProtection{enabled:true,..Default::default()},"owner").unwrap();
assert_eq!(p.authorize(&request("editor",WorkbookAction::EditValues)).reason,Some(ProtectionError::ProtectedCell.to_string()));
p.set_cell_locked(0,CellCoord{row:1,column:1},false,"owner").unwrap();
assert!(p.authorize(&request("editor",WorkbookAction::EditValues)).allowed);
}
 #[test]fn worksheet_flags_gate_structural_operations(){let mut p=manager();
p.configure_sheet(0,SheetProtection{enabled:true,flags:ProtectionFlags{insert_rows:true,..Default::default()},..Default::default()},"owner").unwrap();
assert!(p.authorize(&request("editor",WorkbookAction::InsertRows)).allowed);
assert!(!p.authorize(&request("editor",WorkbookAction::DeleteRows)).allowed);
}
 #[test]fn row_and_column_format_permissions_are_independent(){let mut p=manager();
p.configure_sheet(0,SheetProtection{enabled:true,flags:ProtectionFlags{format_rows:true,..Default::default()},..Default::default()},"owner").unwrap();
assert!(p.authorize(&request("editor",WorkbookAction::FormatRows)).allowed);
assert!(!p.authorize(&request("editor",WorkbookAction::FormatColumns)).allowed);
assert!(!p.authorize(&request("editor",WorkbookAction::FormatCells)).allowed);
}
 #[test]fn editable_ranges_can_grant_cell_exceptions(){let mut p=manager();
p.configure_sheet(0,SheetProtection{enabled:true,..Default::default()},"owner").unwrap();
let mut users=BTreeSet::new();
users.insert("editor".into());
p.add_editable_range(0,CellRange{first:CellCoord{row:1,column:1},last:CellCoord{row:2,column:2}},users,"Input area".into(),"owner").unwrap();
assert!(p.authorize(&request("editor",WorkbookAction::EditValues)).allowed);
}
 #[test]fn viewer_cannot_edit_or_manage_protection(){let mut p=manager();
p.grants.insert("view".into(),PrincipalGrant{principal:"view".into(),level:AccessLevel::Viewer,can_export:false,can_manage_protection:false});
assert!(!p.authorize(&request("view",WorkbookAction::EditValues)).allowed);
assert_eq!(p.configure_sheet(0,SheetProtection::default(),"view"),Err(ProtectionError::PermissionDenied));
}
 #[test]fn audit_log_is_bounded_and_records_denials(){let mut p=manager();
p.configure_sheet(0,SheetProtection{enabled:true,..Default::default()},"owner").unwrap();
let result=p.authorize(&request("editor",WorkbookAction::EditValues));
assert!(!result.allowed);
assert_eq!(p.audit_events().last().unwrap().allowed,false);
}
 #[test]fn workbook_structure_is_locked_independently(){let mut p=manager();
p.set_workbook_protected(true,"owner").unwrap();
assert!(!p.authorize(&request("editor",WorkbookAction::InsertSheets)).allowed);
assert!(p.authorize(&request("editor",WorkbookAction::EditValues)).allowed);
}
}
