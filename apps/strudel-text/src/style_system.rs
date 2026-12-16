//! Compact paragraph and character style definitions with safe inheritance.
use std::collections::{BTreeMap,BTreeSet};
pub const MAX_STYLES:usize=4_096;pub const MAX_STYLE_NAME:usize=128;pub const MAX_INHERITANCE_DEPTH:usize=64;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Alignment{Start,Center,End,Justify}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum Decoration{None,Underline,DoubleUnderline,Strike,Overline}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum ScriptPosition{Normal,Superscript,Subscript}
#[derive(Clone,Debug,PartialEq,Eq,Default)]pub struct CharacterFormat{pub font_family:Option<String>,pub size_tenths:Option<u16>,pub bold:Option<bool>,pub italic:Option<bool>,pub decoration:Option<Decoration>,pub foreground:Option<[u8;4]>,pub background:Option<[u8;4]>,pub script:Option<ScriptPosition>,pub letter_spacing_tenths:Option<i16>}
#[derive(Clone,Debug,PartialEq,Eq,Default)]pub struct ParagraphFormat{pub alignment:Option<Alignment>,pub space_before_tenths:Option<u16>,pub space_after_tenths:Option<u16>,pub line_spacing_percent:Option<u16>,pub left_indent_tenths:Option<u16>,pub right_indent_tenths:Option<u16>,pub first_line_indent_tenths:Option<i16>,pub keep_with_next:Option<bool>,pub page_break_before:Option<bool>,pub widow_control:Option<bool>}
#[derive(Clone,Debug,PartialEq,Eq)]pub struct TextStyle{pub id:u32,pub name:String,pub based_on:Option<u32>,pub character:CharacterFormat,pub paragraph:ParagraphFormat,pub builtin:bool}
#[derive(Clone,Debug,PartialEq,Eq)]pub enum StyleError{EmptyName,DuplicateName,MissingStyle,CircularInheritance,InheritanceTooDeep,ResourceLimit,InvalidValue,BuiltinStyle}
#[derive(Clone,Debug,Default)]pub struct StyleCatalog{styles:BTreeMap<u32,TextStyle>,next_id:u32}
impl StyleCatalog{
 pub fn len(&self)->usize{self.styles.len()}pub fn iter(&self)->impl Iterator<Item=&TextStyle>{self.styles.values()}pub fn get(&self,id:u32)->Option<&TextStyle>{self.styles.get(&id)}
 pub fn insert(&mut self,mut style:TextStyle)->Result<u32,StyleError>{
  let name=style.name.trim();if name.is_empty(){return Err(StyleError::EmptyName)}if name.len()>MAX_STYLE_NAME{return Err(StyleError::ResourceLimit)}
  if self.styles.len()>=MAX_STYLES&&!self.styles.contains_key(&style.id){return Err(StyleError::ResourceLimit)}
  if self.styles.values().any(|existing|existing.id!=style.id&&existing.name.eq_ignore_ascii_case(name)){return Err(StyleError::DuplicateName)}
  if let Some(parent)=style.based_on{if !self.styles.contains_key(&parent){return Err(StyleError::MissingStyle)}if parent==style.id{return Err(StyleError::CircularInheritance)}}
  style.name=name.to_owned();if style.id==0{self.next_id=self.next_id.checked_add(1).ok_or(StyleError::ResourceLimit)?;style.id=self.next_id;}
  let id=style.id;
  let previous=self.styles.insert(id,style);
  if let Err(error)=self.validate_chain(id){
   if let Some(previous)=previous{self.styles.insert(id,previous);}else{self.styles.remove(&id);}
   return Err(error);
  }
  Ok(id)
 }
 pub fn remove(&mut self,id:u32)->Result<TextStyle,StyleError>{let style=self.styles.get(&id).ok_or(StyleError::MissingStyle)?;if style.builtin{return Err(StyleError::BuiltinStyle)}if self.styles.values().any(|item|item.based_on==Some(id)){return Err(StyleError::InvalidValue)}self.styles.remove(&id).ok_or(StyleError::MissingStyle)}
 pub fn rename(&mut self,id:u32,name:&str)->Result<(),StyleError>{let name=name.trim();if name.is_empty(){return Err(StyleError::EmptyName)}if self.styles.values().any(|item|item.id!=id&&item.name.eq_ignore_ascii_case(name)){return Err(StyleError::DuplicateName)}let style=self.styles.get_mut(&id).ok_or(StyleError::MissingStyle)?;if style.builtin{return Err(StyleError::BuiltinStyle)}style.name=name.to_owned();Ok(())}
 pub fn validate_chain(&self,id:u32)->Result<(),StyleError>{let mut seen=BTreeSet::new();let mut current=Some(id);let mut depth=0;while let Some(next)=current{if !seen.insert(next){return Err(StyleError::CircularInheritance)}depth+=1;if depth>MAX_INHERITANCE_DEPTH{return Err(StyleError::InheritanceTooDeep)}current=self.styles.get(&next).ok_or(StyleError::MissingStyle)?.based_on;}Ok(())}
 pub fn resolve(&self,id:u32)->Result<ResolvedStyle,StyleError>{
  self.validate_chain(id)?;let mut chain=Vec::new();let mut current=Some(id);while let Some(next)=current{let style=self.styles.get(&next).ok_or(StyleError::MissingStyle)?;chain.push(style);current=style.based_on;}
  chain.reverse();let mut result=ResolvedStyle::default();for style in chain{merge_character(&mut result.character,&style.character);merge_paragraph(&mut result.paragraph,&style.paragraph);}Ok(result)
 }
 pub fn duplicate(&mut self,id:u32,name:&str)->Result<u32,StyleError>{let mut style=self.styles.get(&id).cloned().ok_or(StyleError::MissingStyle)?;style.id=0;style.name=name.to_owned();style.builtin=false;self.insert(style)}
 pub fn validate_all(&self)->Result<(),StyleError>{for id in self.styles.keys(){self.validate_chain(*id)?;}Ok(())}
}
#[derive(Clone,Debug,PartialEq,Eq,Default)]pub struct ResolvedStyle{pub character:CharacterFormat,pub paragraph:ParagraphFormat}
fn merge_character(target:&mut CharacterFormat,source:&CharacterFormat){if source.font_family.is_some(){target.font_family=source.font_family.clone()}if source.size_tenths.is_some(){target.size_tenths=source.size_tenths}if source.bold.is_some(){target.bold=source.bold}if source.italic.is_some(){target.italic=source.italic}if source.decoration.is_some(){target.decoration=source.decoration}if source.foreground.is_some(){target.foreground=source.foreground}if source.background.is_some(){target.background=source.background}if source.script.is_some(){target.script=source.script}if source.letter_spacing_tenths.is_some(){target.letter_spacing_tenths=source.letter_spacing_tenths}}
fn merge_paragraph(target:&mut ParagraphFormat,source:&ParagraphFormat){if source.alignment.is_some(){target.alignment=source.alignment}if source.space_before_tenths.is_some(){target.space_before_tenths=source.space_before_tenths}if source.space_after_tenths.is_some(){target.space_after_tenths=source.space_after_tenths}if source.line_spacing_percent.is_some(){target.line_spacing_percent=source.line_spacing_percent}if source.left_indent_tenths.is_some(){target.left_indent_tenths=source.left_indent_tenths}if source.right_indent_tenths.is_some(){target.right_indent_tenths=source.right_indent_tenths}if source.first_line_indent_tenths.is_some(){target.first_line_indent_tenths=source.first_line_indent_tenths}if source.keep_with_next.is_some(){target.keep_with_next=source.keep_with_next}if source.page_break_before.is_some(){target.page_break_before=source.page_break_before}if source.widow_control.is_some(){target.widow_control=source.widow_control}}
#[cfg(test)]mod tests{use super::*;fn style(id:u32,name:&str,parent:Option<u32>)->TextStyle{TextStyle{id,name:name.into(),based_on:parent,character:CharacterFormat::default(),paragraph:ParagraphFormat::default(),builtin:false}}
#[test]fn child_inherits_parent_properties(){let mut catalog=StyleCatalog::default();let mut base=style(1,"Base",None);base.character.bold=Some(true);base.paragraph.alignment=Some(Alignment::Center);catalog.insert(base).unwrap();let mut child=style(2,"Child",Some(1));child.character.italic=Some(true);catalog.insert(child).unwrap();let resolved=catalog.resolve(2).unwrap();assert_eq!(resolved.character.bold,Some(true));assert_eq!(resolved.character.italic,Some(true));assert_eq!(resolved.paragraph.alignment,Some(Alignment::Center));}
#[test]fn duplicate_names_are_case_insensitive(){let mut c=StyleCatalog::default();c.insert(style(1,"Body",None)).unwrap();assert_eq!(c.insert(style(2,"body",None)),Err(StyleError::DuplicateName));}
#[test]fn cycles_are_rejected(){let mut c=StyleCatalog::default();c.insert(style(1,"One",None)).unwrap();let mut two=style(2,"Two",Some(1));c.insert(two.clone()).unwrap();two.based_on=Some(2);assert_eq!(c.insert(two),Err(StyleError::CircularInheritance));}
#[test]fn builtins_cannot_be_deleted(){let mut c=StyleCatalog::default();let mut builtin=style(1,"Normal",None);builtin.builtin=true;c.insert(builtin).unwrap();assert_eq!(c.remove(1),Err(StyleError::BuiltinStyle));}
#[test]fn child_precedence_overrides_parent(){let mut c=StyleCatalog::default();let mut a=style(1,"A",None);a.character.size_tenths=Some(120);c.insert(a).unwrap();let mut b=style(2,"B",Some(1));b.character.size_tenths=Some(180);c.insert(b).unwrap();assert_eq!(c.resolve(2).unwrap().character.size_tenths,Some(180));}
}
