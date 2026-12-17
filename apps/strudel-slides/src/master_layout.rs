//! Reusable slide masters, placeholder geometry and deterministic theme inheritance.
use crate::presentation::{Presentation,Rect,Size,Slide,SlideObject};

use std::collections::{BTreeMap,BTreeSet};

pub const MAX_MASTERS:usize=512;

pub const MAX_MASTER_ELEMENTS:usize=256;

pub const MAX_MASTER_NAME_BYTES:usize=128;

pub const MAX_THEME_COLORS:usize=64;

pub const MAX_THEME_FONTS:usize=32;

#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Hash)]
pub struct MasterId(pub u64);

#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Hash)]
pub struct MasterElementId(pub u64);

#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Hash)]
pub enum PlaceholderKind{Title,Subtitle,Body,Caption,Footer,Header,PageNumber,Date,Image,Chart,Table,Custom}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum PlaceholderFit{Contain,Cover,Stretch,TextAutoFit,Clip}
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub enum MasterLayer{Background,Content,Foreground}
#[derive(Debug,Clone,PartialEq)]
pub struct PlaceholderStyle{pub font_family:String,pub font_size:f32,pub bold:bool,pub italic:bool,pub color:String,pub fill:Option<String>,pub line_spacing:f32,pub fit:PlaceholderFit}
impl Default for PlaceholderStyle{fn default()->Self{Self{font_family:"Inter".into(),font_size:28.0,bold:false,italic:false,color:"#17152B".into(),fill:None,line_spacing:1.2,fit:PlaceholderFit::TextAutoFit}}}
impl PlaceholderStyle{
 pub fn validate(&self)->Result<(),MasterError>{if self.font_family.is_empty()||self.font_family.len()>128||!self.font_size.is_finite()||!(4.0..=240.0).contains(&self.font_size)||!self.line_spacing.is_finite()||!(0.5..=4.0).contains(&self.line_spacing)||!valid_color(&self.color)||self.fill.as_ref().is_some_and(|c|!valid_color(c)){return Err(MasterError::InvalidStyle);
}Ok(())}
}
#[derive(Debug,Clone,PartialEq)]
pub struct MasterElement{pub id:MasterElementId,pub kind:PlaceholderKind,pub bounds:Rect,pub style:PlaceholderStyle,pub layer:MasterLayer,pub visible:bool,pub locked:bool,pub label:String,pub fit:PlaceholderFit}
impl MasterElement{pub fn validate(&self)->Result<(),MasterError>{if self.id.0==0||self.label.len()>MAX_MASTER_NAME_BYTES{return Err(MasterError::InvalidElement);
}self.bounds.validate().map_err(|_|MasterError::InvalidGeometry)?;
self.style.validate()?;
Ok(())}}
#[derive(Debug,Clone,PartialEq)]
pub struct MasterTheme{pub colors:BTreeMap<String,String>,pub fonts:BTreeMap<String,String>,pub default_style:PlaceholderStyle,pub background:String}
impl Default for MasterTheme{fn default()->Self{let mut colors=BTreeMap::new();
colors.insert("primary".into(),"#6D35D4".into());
colors.insert("secondary".into(),"#B34AE8".into());
colors.insert("text".into(),"#17152B".into());
colors.insert("background".into(),"#FFFFFF".into());
let mut fonts=BTreeMap::new();
fonts.insert("heading".into(),"Inter".into());
fonts.insert("body".into(),"Inter".into());
Self{colors,fonts,default_style:PlaceholderStyle::default(),background:"#FFFFFF".into()}}}
impl MasterTheme{
 pub fn validate(&self)->Result<(),MasterError>{if self.colors.len()>MAX_THEME_COLORS||self.fonts.len()>MAX_THEME_FONTS||!valid_color(&self.background){return Err(MasterError::InvalidTheme);
}for(key,value)in &self.colors{if key.is_empty()||key.len()>64||!valid_color(value){return Err(MasterError::InvalidTheme);
}}for(key,value)in &self.fonts{if key.is_empty()||key.len()>64||value.is_empty()||value.len()>128{return Err(MasterError::InvalidTheme);
}}self.default_style.validate()}
 pub fn color(&self,token:&str)->Option<&str>{self.colors.get(token).map(String::as_str)}
 pub fn font(&self,token:&str)->Option<&str>{self.fonts.get(token).map(String::as_str)}
}
#[derive(Debug,Clone,PartialEq)]
pub struct SlideMaster{pub id:MasterId,pub name:String,pub theme:MasterTheme,pub elements:Vec<MasterElement>,pub page_size:Size,pub parent:Option<MasterId>,pub revision:u64}
impl SlideMaster{
 pub fn validate(&self)->Result<(),MasterError>{if self.id.0==0||self.name.trim().is_empty()||self.name.len()>MAX_MASTER_NAME_BYTES||self.elements.len()>MAX_MASTER_ELEMENTS||!self.page_size.width.is_finite()||!self.page_size.height.is_finite()||self.page_size.width<=0.0||self.page_size.height<=0.0||self.page_size.width>20_000.0||self.page_size.height>20_000.0{return Err(MasterError::InvalidMaster);
}self.theme.validate()?;
let mut ids=BTreeSet::new();
for element in &self.elements{element.validate()?;
if !ids.insert(element.id){return Err(MasterError::DuplicateElement);
}}Ok(())}
 pub fn element(&self,id:MasterElementId)->Option<&MasterElement>{self.elements.iter().find(|element|element.id==id)}
 pub fn elements_for(&self,kind:PlaceholderKind)->impl Iterator<Item=&MasterElement>{self.elements.iter().filter(move|element|element.kind==kind&&element.visible)}
 pub fn next_element_id(&self)->MasterElementId{MasterElementId(self.elements.iter().map(|e|e.id.0).max().unwrap_or(0).saturating_add(1))}
 pub fn add_element(&mut self,mut element:MasterElement)->Result<MasterElementId,MasterError>{if self.elements.len()>=MAX_MASTER_ELEMENTS{return Err(MasterError::ResourceLimit);
}if element.id.0==0{element.id=self.next_element_id();
}if self.element(element.id).is_some(){return Err(MasterError::DuplicateElement);
}element.validate()?;
let id=element.id;
self.elements.push(element);
self.revision=self.revision.saturating_add(1);
Ok(id)}
 pub fn remove_element(&mut self,id:MasterElementId)->Result<MasterElement,MasterError>{let index=self.elements.iter().position(|e|e.id==id).ok_or(MasterError::MissingElement)?;
let removed=self.elements.remove(index);
self.revision=self.revision.saturating_add(1);
Ok(removed)}
 pub fn replace_element(&mut self,id:MasterElementId,mut element:MasterElement)->Result<(),MasterError>{if self.element(id).is_none(){return Err(MasterError::MissingElement);
}element.id=id;
element.validate()?;
self.elements.iter_mut().find(|e|e.id==id).map(|target|*target=element);
self.revision=self.revision.saturating_add(1);
Ok(())}
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum MasterError{InvalidMaster,InvalidElement,InvalidGeometry,InvalidStyle,InvalidTheme,DuplicateElement,MissingElement,DuplicateMaster,MissingMaster,ParentCycle,MissingParent,ResourceLimit,InvalidAssignment,InvalidPresentationSize}
impl std::fmt::Display for MasterError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidMaster=>"slide master definition is invalid",Self::InvalidElement=>"master element is invalid",Self::InvalidGeometry=>"master element geometry is invalid",Self::InvalidStyle=>"master text or shape style is invalid",Self::InvalidTheme=>"master theme is invalid",Self::DuplicateElement=>"master element identifier already exists",Self::MissingElement=>"master element does not exist",Self::DuplicateMaster=>"master identifier or name already exists",Self::MissingMaster=>"slide master does not exist",Self::ParentCycle=>"master inheritance contains a cycle",Self::MissingParent=>"parent master does not exist",Self::ResourceLimit=>"master registry resource limit exceeded",Self::InvalidAssignment=>"placeholder assignment is invalid",Self::InvalidPresentationSize=>"presentation page size differs from the master"})}}
impl std::error::Error for MasterError{}
fn valid_color(value:&str)->bool{let bytes=value.as_bytes();
bytes.len()==7&&bytes[0]==b'#'&&bytes[1..].iter().all(u8::is_ascii_hexdigit)}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct PlaceholderAssignment{pub object_ids:BTreeMap<PlaceholderKind,u64>}
impl PlaceholderAssignment{
 pub fn assign(&mut self,kind:PlaceholderKind,object_id:u64)->Result<(),MasterError>{if object_id==0{return Err(MasterError::InvalidAssignment);
}self.object_ids.insert(kind,object_id);
Ok(())}
 pub fn clear(&mut self,kind:PlaceholderKind){self.object_ids.remove(&kind);
}
 pub fn object(&self,kind:PlaceholderKind)->Option<u64>{self.object_ids.get(&kind).copied()}
 pub fn validate_for(&self,slide:&Slide)->Result<(),MasterError>{let ids=slide.objects.iter().map(|o|o.id).collect::<BTreeSet<_>>();
if self.object_ids.values().any(|id|!ids.contains(id)){Err(MasterError::InvalidAssignment)}else{Ok(())}}
}
#[derive(Debug,Clone,PartialEq)]
pub struct ResolvedMasterElement{pub source:MasterElementId,pub kind:PlaceholderKind,pub bounds:Rect,pub style:PlaceholderStyle,pub layer:MasterLayer,pub visible:bool,pub assigned_object:Option<u64>,pub fit:PlaceholderFit}
#[derive(Debug,Clone,PartialEq)]
pub struct ResolvedMaster{pub id:MasterId,pub name:String,pub background:String,pub page_size:Size,pub elements:Vec<ResolvedMasterElement>,pub revision_chain:Vec<MasterId>}
#[derive(Debug,Clone,PartialEq,Default)]
pub struct MasterRegistry{masters:BTreeMap<MasterId,SlideMaster>,assignments:BTreeMap<u64,MasterId>}
impl MasterRegistry{
 pub fn len(&self)->usize{self.masters.len()}pub fn is_empty(&self)->bool{self.masters.is_empty()}
 pub fn get(&self,id:MasterId)->Option<&SlideMaster>{self.masters.get(&id)}
 pub fn iter(&self)->impl Iterator<Item=&SlideMaster>{self.masters.values()}
 pub fn add(&mut self,master:SlideMaster)->Result<(),MasterError>{master.validate()?;
if self.masters.len()>=MAX_MASTERS{return Err(MasterError::ResourceLimit);
}if self.masters.contains_key(&master.id)||self.masters.values().any(|m|m.name.eq_ignore_ascii_case(&master.name)){return Err(MasterError::DuplicateMaster);
}if master.parent.is_some_and(|parent|!self.masters.contains_key(&parent)){return Err(MasterError::MissingParent);
}self.masters.insert(master.id,master);
Ok(())}
 pub fn replace(&mut self,id:MasterId,mut master:SlideMaster)->Result<(),MasterError>{
  if !self.masters.contains_key(&id){return Err(MasterError::MissingMaster);}
  master.id=id;
  master.validate()?;
  if master.parent==Some(id){return Err(MasterError::ParentCycle);}
  if master.parent.is_some_and(|p|!self.masters.contains_key(&p)){return Err(MasterError::MissingParent);}
  if self.masters.values().any(|m|m.id!=id&&m.name.eq_ignore_ascii_case(&master.name)){return Err(MasterError::DuplicateMaster);}
  let mut proposed=self.clone();
  proposed.masters.insert(id,master);
  proposed.validate_inheritance()?;
  self.masters=proposed.masters;
  for item in self.masters.values_mut(){item.revision=item.revision.saturating_add(1);}
  Ok(())
 }

 pub fn remove(&mut self,id:MasterId)->Result<SlideMaster,MasterError>{if self.masters.values().any(|m|m.parent==Some(id)){return Err(MasterError::MissingParent);
}let removed=self.masters.remove(&id).ok_or(MasterError::MissingMaster)?;
self.assignments.retain(|_,master|*master!=id);
Ok(removed)}
 pub fn assign(&mut self,slide_id:u64,master_id:MasterId)->Result<(),MasterError>{if slide_id==0||!self.masters.contains_key(&master_id){return Err(MasterError::InvalidAssignment);
}self.assignments.insert(slide_id,master_id);
Ok(())}
 pub fn unassign(&mut self,slide_id:u64){self.assignments.remove(&slide_id);
}
 pub fn assigned(&self,slide_id:u64)->Option<MasterId>{self.assignments.get(&slide_id).copied()}
 pub fn validate_inheritance(&self)->Result<(),MasterError>{for master in self.masters.values(){let mut seen=BTreeSet::new();
let mut current=Some(master.id);
while let Some(id)=current{if !seen.insert(id){return Err(MasterError::ParentCycle);
}let item=self.masters.get(&id).ok_or(MasterError::MissingParent)?;
current=item.parent;
}}Ok(())}
 pub fn resolve(&self,id:MasterId,assignment:&PlaceholderAssignment)->Result<ResolvedMaster,MasterError>{
  self.validate_inheritance()?;
let mut chain=Vec::new();
let mut current=Some(id);
while let Some(master_id)=current{let master=self.masters.get(&master_id).ok_or(MasterError::MissingMaster)?;
chain.push(master_id);
current=master.parent;
}
  chain.reverse();
let root=self.masters.get(&id).ok_or(MasterError::MissingMaster)?;
let mut elements=BTreeMap::<MasterElementId,ResolvedMasterElement>::new();
let mut background=root.theme.background.clone();

  for master_id in &chain{let master=self.masters.get(master_id).unwrap();
background=master.theme.background.clone();
for element in &master.elements{elements.insert(element.id,ResolvedMasterElement{source:element.id,kind:element.kind,bounds:element.bounds,style:element.style.clone(),layer:element.layer,visible:element.visible,assigned_object:assignment.object(element.kind),fit:element.fit});
}}
  let mut result=elements.into_values().collect::<Vec<_>>();
result.sort_by_key(|e|(e.layer,e.source));
Ok(ResolvedMaster{id,name:root.name.clone(),background,page_size:root.page_size,elements:result,revision_chain:chain})
 }
 pub fn validate_for_presentation(&self,presentation:&Presentation)->Result<(),MasterError>{self.validate_inheritance()?;
let ids=presentation.slides.iter().map(|s|s.id).collect::<BTreeSet<_>>();
if self.assignments.keys().any(|id|!ids.contains(id)){return Err(MasterError::InvalidAssignment);
}for slide in &presentation.slides{if let Some(id)=self.assigned(slide.id){let master=self.get(id).ok_or(MasterError::MissingMaster)?;
if (master.page_size.width-presentation.page_size.width).abs()>0.1||(master.page_size.height-presentation.page_size.height).abs()>0.1{return Err(MasterError::InvalidPresentationSize);
}}}Ok(())}
 pub fn reconcile_slide(&mut self,slide_id:u64){self.assignments.remove(&slide_id);
}
}
pub fn master_for_slide<'a>(registry:&'a MasterRegistry,slide:&Slide)->Option<&'a SlideMaster>{registry.assigned(slide.id).and_then(|id|registry.get(id))}
pub fn object_matches_placeholder(object:&SlideObject,kind:PlaceholderKind)->bool{matches!((object,kind),(SlideObject::TextBox{..},PlaceholderKind::Title|PlaceholderKind::Subtitle|PlaceholderKind::Body|PlaceholderKind::Caption|PlaceholderKind::Footer|PlaceholderKind::Header|PlaceholderKind::PageNumber|PlaceholderKind::Date|PlaceholderKind::Custom)|(SlideObject::Image{..},PlaceholderKind::Image))}
#[cfg(test)]mod tests{
 use super::*;
use crate::presentation::Presentation;

 fn element(id:u64,kind:PlaceholderKind)->MasterElement{MasterElement{id:MasterElementId(id),kind,bounds:Rect{x:40.0,y:30.0,width:500.0,height:100.0},style:PlaceholderStyle::default(),layer:MasterLayer::Content,visible:true,locked:false,label:String::new(),fit:PlaceholderFit::Contain}}
 fn master(id:u64,name:&str,parent:Option<MasterId>)->SlideMaster{SlideMaster{id:MasterId(id),name:name.into(),theme:MasterTheme::default(),elements:vec![element(1,PlaceholderKind::Title)],page_size:Size::default(),parent,revision:0}}
 #[test]fn validates_style_geometry_and_color_tokens(){assert!(element(1,PlaceholderKind::Title).validate().is_ok());
let mut item=element(2,PlaceholderKind::Body);
item.style.color="purple".into();
assert_eq!(item.validate(),Err(MasterError::InvalidStyle));
}
 #[test]fn master_catalog_rejects_duplicate_ids_and_names(){let mut registry=MasterRegistry::default();
registry.add(master(1,"Clean",None)).unwrap();
assert_eq!(registry.add(master(1,"Other",None)),Err(MasterError::DuplicateMaster));
assert_eq!(registry.add(master(2,"clean",None)),Err(MasterError::DuplicateMaster));
}
 #[test]fn child_master_inherits_parent_elements_and_overrides_same_ids(){let mut registry=MasterRegistry::default();
registry.add(master(1,"Base",None)).unwrap();
let mut child=master(2,"Title",Some(MasterId(1)));
child.elements[0].label="Override".into();
child.elements.push(element(2,PlaceholderKind::Footer));
registry.add(child).unwrap();
let resolved=registry.resolve(MasterId(2),&Default::default()).unwrap();
assert_eq!(resolved.elements.len(),2);
assert_eq!(resolved.elements.iter().find(|e|e.source==MasterElementId(1)).unwrap().source,MasterElementId(1));
assert_eq!(resolved.revision_chain,vec![MasterId(1),MasterId(2)]);
}
 #[test]fn assignment_requires_existing_master_and_nonzero_slide(){let mut registry=MasterRegistry::default();
registry.add(master(1,"Base",None)).unwrap();
assert_eq!(registry.assign(0,MasterId(1)),Err(MasterError::InvalidAssignment));
assert_eq!(registry.assign(1,MasterId(9)),Err(MasterError::InvalidAssignment));
registry.assign(1,MasterId(1)).unwrap();
assert_eq!(registry.assigned(1),Some(MasterId(1)));
}
 #[test]fn parent_masters_cannot_be_removed_while_in_use(){let mut registry=MasterRegistry::default();
registry.add(master(1,"Base",None)).unwrap();
registry.add(master(2,"Child",Some(MasterId(1)))).unwrap();
assert_eq!(registry.remove(MasterId(1)),Err(MasterError::MissingParent));
}
 #[test]fn placeholder_assignment_checks_slide_object_ids(){let mut presentation=Presentation::default();
let slide=&mut presentation.slides[0];
slide.add_object(Rect{x:1.0,y:1.0,width:10.0,height:10.0},SlideObject::TextBox{text:"Title".into(),font_size:24.0,bold:true,italic:false}).unwrap();
let mut assignment=PlaceholderAssignment::default();
assignment.assign(PlaceholderKind::Title,1).unwrap();
assert!(assignment.validate_for(slide).is_ok());
}
 #[test]fn presentation_assignment_checks_page_dimensions(){let mut presentation=Presentation::default();
let mut registry=MasterRegistry::default();
let mut item=master(1,"Base",None);
item.page_size=Size{width:1920.0,height:1080.0};
registry.add(item).unwrap();
registry.assign(presentation.slides[0].id,MasterId(1)).unwrap();
assert_eq!(registry.validate_for_presentation(&presentation),Err(MasterError::InvalidPresentationSize));
}
 #[test]fn registry_inheritance_is_cycle_safe(){let mut registry=MasterRegistry::default();
registry.add(master(1,"Base",None)).unwrap();
let mut child=master(2,"Child",Some(MasterId(1)));
registry.add(child.clone()).unwrap();
child.parent=Some(MasterId(2));
assert_eq!(registry.replace(MasterId(2),child),Err(MasterError::ParentCycle));
}
 #[test]fn text_and_image_objects_match_only_compatible_placeholders(){let text=SlideObject::TextBox{text:"x".into(),font_size:10.0,bold:false,italic:false};
let image=SlideObject::Image{source:String::new(),alt_text:String::new()};
assert!(object_matches_placeholder(&text,PlaceholderKind::Title));
assert!(!object_matches_placeholder(&image,PlaceholderKind::Title));
assert!(object_matches_placeholder(&image,PlaceholderKind::Image));
}
}

#[cfg(test)]
mod master_replace_atomicity_tests{
 use super::*;
 fn master(id:u64,name:&str,parent:Option<MasterId>)->SlideMaster{SlideMaster{id:MasterId(id),name:name.into(),theme:MasterTheme::default(),elements:vec![MasterElement{id:MasterElementId(1),kind:PlaceholderKind::Title,bounds:Rect{x:40.0,y:30.0,width:500.0,height:100.0},style:PlaceholderStyle::default(),layer:MasterLayer::Content,visible:true,locked:false,label:String::new(),fit:PlaceholderFit::Contain}],page_size:Size::default(),parent,revision:0}}
 #[test]
 fn failed_cycle_replacement_preserves_original_registry(){
  let mut registry=MasterRegistry::default();
  registry.add(master(1,"Base",None)).unwrap();
  registry.add(master(2,"Child",Some(MasterId(1)))).unwrap();
  let before=registry.clone();
  let mut replacement=master(1,"Base",Some(MasterId(2)));
  replacement.elements[0].label="attempted".into();
  assert_eq!(registry.replace(MasterId(1),replacement),Err(MasterError::ParentCycle));
  assert_eq!(registry,before);
 }
}
