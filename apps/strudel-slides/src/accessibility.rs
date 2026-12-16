//! Presentation reading order, accessibility descriptions and focus navigation.
use std::collections::{BTreeMap,BTreeSet};
pub const MAX_FOCUSABLE_OBJECTS:usize=100_000;pub const MAX_DESCRIPTION_BYTES:usize=2_048;
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Hash)]pub struct AccessibleId(pub u64);
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum AccessibleRole{Slide,Heading,Text,Image,Chart,Table,Shape,Group,Decorative,Control}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum LiveRegion{Off,Polite,Assertive}
#[derive(Clone,Debug,PartialEq,Eq)]pub struct AccessibleObject{pub id:AccessibleId,pub role:AccessibleRole,pub name:String,pub description:String,pub decorative:bool,pub focusable:bool,pub live_region:LiveRegion,pub parent:Option<AccessibleId>}
#[derive(Clone,Debug,PartialEq,Eq)]pub enum AccessibilityError{EmptyName,DescriptionTooLarge,DuplicateId,MissingParent,InvalidParent,ResourceLimit,FocusCycle}
#[derive(Clone,Debug,Default)]pub struct AccessibilityTree{objects:BTreeMap<AccessibleId,AccessibleObject>,reading_order:Vec<AccessibleId>,focus_order:Vec<AccessibleId>}
impl AccessibilityTree{
 pub fn insert(&mut self,object:AccessibleObject)->Result<(),AccessibilityError>{
  if self.objects.len()>=MAX_FOCUSABLE_OBJECTS&&!self.objects.contains_key(&object.id){return Err(AccessibilityError::ResourceLimit)}
  if self.objects.contains_key(&object.id){return Err(AccessibilityError::DuplicateId)}
  if !object.decorative&&object.name.trim().is_empty(){return Err(AccessibilityError::EmptyName)}
  if object.description.len()>MAX_DESCRIPTION_BYTES{return Err(AccessibilityError::DescriptionTooLarge)}
  if let Some(parent)=object.parent{if !self.objects.contains_key(&parent){return Err(AccessibilityError::MissingParent)}if parent==object.id{return Err(AccessibilityError::InvalidParent)}}
  let id=object.id;let focusable=object.focusable&&!object.decorative;self.objects.insert(id,object);self.reading_order.push(id);if focusable{self.focus_order.push(id)}Ok(())
 }
 pub fn get(&self,id:AccessibleId)->Option<&AccessibleObject>{self.objects.get(&id)}
 pub fn remove(&mut self,id:AccessibleId)->Result<AccessibleObject,AccessibilityError>{
  if self.objects.values().any(|object|object.parent==Some(id)){return Err(AccessibilityError::InvalidParent)}
  let object=self.objects.remove(&id).ok_or(AccessibilityError::MissingParent)?;self.reading_order.retain(|candidate|*candidate!=id);self.focus_order.retain(|candidate|*candidate!=id);Ok(object)
 }
 pub fn set_reading_order(&mut self,order:Vec<AccessibleId>)->Result<(),AccessibilityError>{
  if order.len()!=self.objects.len(){return Err(AccessibilityError::InvalidParent)}
  let mut seen=BTreeSet::new();for id in &order{if !self.objects.contains_key(id)||!seen.insert(*id){return Err(AccessibilityError::InvalidParent)}}
  self.reading_order=order;Ok(())
 }
 pub fn set_focus_order(&mut self,order:Vec<AccessibleId>)->Result<(),AccessibilityError>{
  let expected:BTreeSet<_>=self.objects.values().filter(|object|object.focusable&&!object.decorative).map(|object|object.id).collect();
  let actual:BTreeSet<_>=order.iter().copied().collect();if actual!=expected||actual.len()!=order.len(){return Err(AccessibilityError::InvalidParent)}
  self.focus_order=order;Ok(())
 }
 pub fn reading_order(&self)->impl Iterator<Item=&AccessibleObject>{self.reading_order.iter().filter_map(|id|self.objects.get(id))}
 pub fn focus_order(&self)->impl Iterator<Item=&AccessibleObject>{self.focus_order.iter().filter_map(|id|self.objects.get(id))}
 pub fn next_focus(&self,current:Option<AccessibleId>,backwards:bool)->Option<AccessibleId>{
  if self.focus_order.is_empty(){return None}let index=current.and_then(|id|self.focus_order.iter().position(|candidate|*candidate==id));
  match(index,backwards){(Some(0),true)=>self.focus_order.last().copied(),(Some(index),true)=>self.focus_order.get(index-1).copied(),(Some(index),false)=>self.focus_order.get((index+1)%self.focus_order.len()).copied(),(None,true)=>self.focus_order.last().copied(),(None,false)=>self.focus_order.first().copied()}
 }
 pub fn validate(&self)->Result<(),AccessibilityError>{
  if self.objects.len()>MAX_FOCUSABLE_OBJECTS{return Err(AccessibilityError::ResourceLimit)}
  for object in self.objects.values(){if let Some(parent)=object.parent{let mut current=Some(parent);let mut depth=0;while let Some(id)=current{if id==object.id{return Err(AccessibilityError::FocusCycle)}depth+=1;if depth>self.objects.len(){return Err(AccessibilityError::FocusCycle)}current=self.objects.get(&id).ok_or(AccessibilityError::MissingParent)?.parent;}}}
  Ok(())
 }
 pub fn audit(&self)->Vec<AccessibilityFinding>{
  let mut findings=Vec::new();for object in self.objects.values(){
   if object.decorative&&(object.focusable||!object.name.is_empty()){findings.push(AccessibilityFinding{id:object.id,code:FindingCode::DecorativeFocusable,message:"Decorative objects should not receive focus or announce a name".into()});}
   if matches!(object.role,AccessibleRole::Image|AccessibleRole::Chart)&&!object.decorative&&object.description.trim().is_empty(){findings.push(AccessibilityFinding{id:object.id,code:FindingCode::MissingDescription,message:"Visual content has no descriptive alternative".into()});}
   if object.role==AccessibleRole::Heading&&object.name.split_whitespace().count()>16{findings.push(AccessibilityFinding{id:object.id,code:FindingCode::LongHeading,message:"Heading is longer than the recommended reading length".into()});}
   if object.live_region==LiveRegion::Assertive&&object.role!=AccessibleRole::Control{findings.push(AccessibilityFinding{id:object.id,code:FindingCode::AssertiveRegion,message:"Assertive announcements should be reserved for urgent state changes".into()});}
  }findings
 }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum FindingCode{DecorativeFocusable,MissingDescription,LongHeading,AssertiveRegion}
#[derive(Clone,Debug,PartialEq,Eq)]pub struct AccessibilityFinding{pub id:AccessibleId,pub code:FindingCode,pub message:String}
#[derive(Clone,Debug,PartialEq,Eq)]pub struct SlideAnnouncement{pub slide_number:usize,pub slide_count:usize,pub title:String,pub summary:String}
pub fn announce_slide(slide_number:usize,slide_count:usize,title:&str,summary:&str)->Option<SlideAnnouncement>{
 if slide_number==0||slide_number>slide_count||slide_count==0{return None}
 Some(SlideAnnouncement{slide_number,slide_count,title:title.chars().take(256).collect(),summary:summary.chars().take(1_024).collect()})
}
#[cfg(test)]mod tests{use super::*;fn object(id:u64,role:AccessibleRole,name:&str,focusable:bool)->AccessibleObject{AccessibleObject{id:AccessibleId(id),role,name:name.into(),description:String::new(),decorative:false,focusable,live_region:LiveRegion::Off,parent:None}}
#[test]fn focus_order_wraps(){let mut tree=AccessibilityTree::default();tree.insert(object(1,AccessibleRole::Control,"First",true)).unwrap();tree.insert(object(2,AccessibleRole::Control,"Second",true)).unwrap();assert_eq!(tree.next_focus(Some(AccessibleId(2)),false),Some(AccessibleId(1)));assert_eq!(tree.next_focus(Some(AccessibleId(1)),true),Some(AccessibleId(2)));}
#[test]fn decorative_objects_are_excluded_from_focus(){let mut tree=AccessibilityTree::default();let mut item=object(1,AccessibleRole::Image,"",false);item.decorative=true;tree.insert(item).unwrap();assert_eq!(tree.focus_order().count(),0);}
#[test]fn images_without_descriptions_are_reported(){let mut tree=AccessibilityTree::default();tree.insert(object(1,AccessibleRole::Image,"Photo",false)).unwrap();assert!(tree.audit().iter().any(|finding|finding.code==FindingCode::MissingDescription));}
#[test]fn reading_order_requires_every_object_once(){let mut tree=AccessibilityTree::default();tree.insert(object(1,AccessibleRole::Text,"A",false)).unwrap();tree.insert(object(2,AccessibleRole::Text,"B",false)).unwrap();assert!(tree.set_reading_order(vec![AccessibleId(2),AccessibleId(1)]).is_ok());assert!(tree.set_reading_order(vec![AccessibleId(1),AccessibleId(1)]).is_err());}
#[test]fn slide_announcement_rejects_invalid_page(){assert!(announce_slide(0,10,"Title","Summary").is_none());assert_eq!(announce_slide(2,10,"Title","Summary").unwrap().slide_number,2);}
}
