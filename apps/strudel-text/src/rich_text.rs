//! Sparse rich-text formatting model with range normalization and bounded edits.
//! Formatting is stored as compact spans; plain documents retain no per-character objects.
use serde::{Deserialize,Serialize};
pub const RICH_TEXT_FORMAT_VERSION:u32=1;
pub const MAX_STYLE_SPANS:usize=100_000;
pub const MAX_PARAGRAPH_STYLES:usize=50_000;
pub const MAX_RICH_TEXT_BYTES:usize=25*1024*1024;
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize,Default)]pub enum FontFamily{#[default]Proportional,Serif,Monospace,SansSerif}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]pub struct CharacterStyle{
 pub bold:bool,pub italic:bool,pub underline:bool,pub strikethrough:bool,
 pub font_family:FontFamily,pub font_size_pt:Option<f32>,pub foreground:Option<String>,pub highlight:Option<String>,
 pub superscript:bool,pub subscript:bool,
}
impl Default for CharacterStyle{fn default()->Self{Self{bold:false,italic:false,underline:false,strikethrough:false,font_family:FontFamily::Proportional,font_size_pt:None,foreground:None,highlight:None,superscript:false,subscript:false}}}
impl CharacterStyle{
 pub fn is_default(&self)->bool{self==&Self::default()}
 pub fn validate(&self)->Result<(),RichTextError>{if self.superscript&&self.subscript{return Err(RichTextError::InvalidStyle);}if self.font_size_pt.is_some_and(|size|!size.is_finite()||!(4.0..=256.0).contains(&size)){return Err(RichTextError::InvalidStyle);}for color in [&self.foreground,&self.highlight].into_iter().flatten(){if !valid_color(color){return Err(RichTextError::InvalidColor);}}Ok(())}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize,Default)]pub enum ParagraphAlignment{#[default]Left,Center,Right,Justify}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]pub struct ParagraphStyle{
 pub alignment:ParagraphAlignment,pub indent_left_pt:f32,pub indent_right_pt:f32,pub first_line_indent_pt:f32,
 pub space_before_pt:f32,pub space_after_pt:f32,pub line_spacing:f32,pub keep_with_next:bool,pub keep_together:bool,
 pub page_break_before:bool,pub background:Option<String>,
}
impl Default for ParagraphStyle{fn default()->Self{Self{alignment:ParagraphAlignment::Left,indent_left_pt:0.0,indent_right_pt:0.0,first_line_indent_pt:0.0,space_before_pt:0.0,space_after_pt:8.0,line_spacing:1.0,keep_with_next:false,keep_together:false,page_break_before:false,background:None}}}
impl ParagraphStyle{
 pub fn validate(&self)->Result<(),RichTextError>{if [self.indent_left_pt,self.indent_right_pt,self.first_line_indent_pt,self.space_before_pt,self.space_after_pt,self.line_spacing].iter().any(|v|!v.is_finite())||self.indent_left_pt<0.0||self.indent_right_pt<0.0||self.space_before_pt<0.0||self.space_after_pt<0.0||!(0.5..=4.0).contains(&self.line_spacing){return Err(RichTextError::InvalidStyle);}if self.background.as_ref().is_some_and(|color|!valid_color(color)){return Err(RichTextError::InvalidColor);}Ok(())}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]pub struct TextRange{pub start:usize,pub end:usize}
impl TextRange{pub fn new(start:usize,end:usize)->Result<Self,RichTextError>{if start>end{Err(RichTextError::InvalidRange)}else{Ok(Self{start,end})}}pub fn len(self)->usize{self.end-self.start}pub fn is_empty(self)->bool{self.start==self.end}pub fn overlaps(self,other:Self)->bool{self.start<other.end&&other.start<self.end}}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]pub struct StyleSpan{pub range:TextRange,pub style:CharacterStyle}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]pub struct ParagraphSpan{pub paragraph:usize,pub style:ParagraphStyle}
#[derive(Debug,Clone,PartialEq)]pub struct TextRun{pub range:TextRange,pub text:String,pub style:CharacterStyle}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]pub struct RichTextDocument{
 pub format_version:u32,pub body:String,#[serde(default)]pub character_spans:Vec<StyleSpan>,#[serde(default)]pub paragraph_spans:Vec<ParagraphSpan>,
}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum RichTextError{InvalidRange,InvalidStyle,InvalidColor,ResourceLimit,UnsupportedVersion(u32),InvalidData}
impl std::fmt::Display for RichTextError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidRange=>"text formatting range is invalid",Self::InvalidStyle=>"text formatting style is invalid",Self::InvalidColor=>"text color must use #RRGGBB",Self::ResourceLimit=>"rich-text document exceeds configured limits",Self::UnsupportedVersion(_)=>"rich-text format version is unsupported",Self::InvalidData=>"rich-text document data is invalid"})}}
impl std::error::Error for RichTextError{}
fn valid_color(value:&str)->bool{value.len()==7&&value.starts_with('#')&&value[1..].bytes().all(|byte|byte.is_ascii_hexdigit())}
impl Default for RichTextDocument{fn default()->Self{Self{format_version:RICH_TEXT_FORMAT_VERSION,body:String::new(),character_spans:Vec::new(),paragraph_spans:Vec::new()}}}
impl RichTextDocument{
 pub fn new(body:impl Into<String>)->Result<Self,RichTextError>{let document=Self{body:body.into(),..Self::default()};document.validate()?;Ok(document)}
 pub fn estimated_heap_bytes(&self)->usize{std::mem::size_of::<Self>().saturating_add(self.body.capacity()).saturating_add(self.character_spans.capacity()*std::mem::size_of::<StyleSpan>()).saturating_add(self.paragraph_spans.capacity()*std::mem::size_of::<ParagraphSpan>()).saturating_add(self.character_spans.iter().map(|span|span.style.foreground.as_ref().map_or(0,String::capacity)+span.style.highlight.as_ref().map_or(0,String::capacity)).sum::<usize>()).saturating_add(self.paragraph_spans.iter().map(|span|span.style.background.as_ref().map_or(0,String::capacity)).sum::<usize>())}
 pub fn validate(&self)->Result<(),RichTextError>{
  if self.format_version!=RICH_TEXT_FORMAT_VERSION{return Err(RichTextError::UnsupportedVersion(self.format_version));}
  if self.body.len()>MAX_RICH_TEXT_BYTES||self.character_spans.len()>MAX_STYLE_SPANS||self.paragraph_spans.len()>MAX_PARAGRAPH_STYLES{return Err(RichTextError::ResourceLimit);}
  let mut previous=0usize;for span in &self.character_spans{if span.range.start>=span.range.end||span.range.start<previous||span.range.end>self.body.len()||!self.body.is_char_boundary(span.range.start)||!self.body.is_char_boundary(span.range.end){return Err(RichTextError::InvalidRange);}span.style.validate()?;previous=span.range.end;}
  let mut previous_paragraph=None;let paragraph_count=self.paragraph_count();for span in &self.paragraph_spans{if span.paragraph>=paragraph_count||previous_paragraph.is_some_and(|index|index>=span.paragraph){return Err(RichTextError::InvalidRange);}span.style.validate()?;previous_paragraph=Some(span.paragraph);}
  Ok(())
 }
 fn check_range(&self,range:TextRange)->Result<(),RichTextError>{if range.start>range.end||range.end>self.body.len()||!self.body.is_char_boundary(range.start)||!self.body.is_char_boundary(range.end){Err(RichTextError::InvalidRange)}else{Ok(())}}
 pub fn paragraph_count(&self)->usize{self.body.bytes().filter(|byte|*byte==b'\n').count()+1}
 pub fn paragraph_index_at(&self,offset:usize)->Result<usize,RichTextError>{if offset>self.body.len()||!self.body.is_char_boundary(offset){return Err(RichTextError::InvalidRange);}Ok(self.body[..offset].bytes().filter(|byte|*byte==b'\n').count())}
 pub fn character_style_at(&self,offset:usize)->Result<CharacterStyle,RichTextError>{if offset>self.body.len()||!self.body.is_char_boundary(offset){return Err(RichTextError::InvalidRange);}Ok(self.character_spans.iter().find(|span|offset>=span.range.start&&offset<span.range.end).map(|span|span.style.clone()).unwrap_or_default())}
 pub fn paragraph_style_at(&self,offset:usize)->Result<ParagraphStyle,RichTextError>{let index=self.paragraph_index_at(offset)?;Ok(self.paragraph_spans.iter().find(|span|span.paragraph==index).map(|span|span.style.clone()).unwrap_or_default())}
 pub fn runs(&self)->Vec<TextRun>{
  if self.body.is_empty(){return Vec::new();}let mut runs=Vec::new();let mut cursor=0usize;
  for span in &self.character_spans{if cursor<span.range.start{runs.push(TextRun{range:TextRange{start:cursor,end:span.range.start},text:self.body[cursor..span.range.start].into(),style:CharacterStyle::default()});}runs.push(TextRun{range:span.range,text:self.body[span.range.start..span.range.end].into(),style:span.style.clone()});cursor=span.range.end;}
  if cursor<self.body.len(){runs.push(TextRun{range:TextRange{start:cursor,end:self.body.len()},text:self.body[cursor..].into(),style:CharacterStyle::default()});}runs
 }
 pub fn apply_character_style(&mut self,range:TextRange,style:CharacterStyle)->Result<(),RichTextError>{
  self.check_range(range)?;style.validate()?;if range.is_empty(){return Ok(());}
  let mut boundaries=vec![0,self.body.len(),range.start,range.end];for span in &self.character_spans{boundaries.push(span.range.start);boundaries.push(span.range.end);}boundaries.sort_unstable();boundaries.dedup();
  let mut output:Vec<StyleSpan>=Vec::new();
  for pair in boundaries.windows(2){let start=pair[0];let end=pair[1];if start==end{continue;}let mut current=self.character_spans.iter().find(|span|start>=span.range.start&&start<span.range.end).map(|span|span.style.clone()).unwrap_or_default();if start>=range.start&&end<=range.end{current=style.clone();}if current.is_default(){continue;}
   if let Some(last)=output.last_mut(){if last.range.end==start&&last.style==current{last.range.end=end;continue;}}
   output.push(StyleSpan{range:TextRange{start,end},style:current});
  }
  if output.len()>MAX_STYLE_SPANS{return Err(RichTextError::ResourceLimit);}self.character_spans=output;Ok(())
 }
 pub fn apply_paragraph_style(&mut self,range:TextRange,style:ParagraphStyle)->Result<usize,RichTextError>{
  self.check_range(range)?;style.validate()?;let first=self.paragraph_index_at(range.start)?;let last=self.paragraph_index_at(range.end)?;
  let requested=last.saturating_sub(first).saturating_add(1);
  if requested>MAX_PARAGRAPH_STYLES{return Err(RichTextError::ResourceLimit);}
  let mut staged=std::collections::BTreeMap::new();
  for span in &self.paragraph_spans{staged.insert(span.paragraph,span.style.clone());}
  let mut changed=0usize;
  for paragraph in first..=last{
   if staged.get(&paragraph)!=Some(&style){staged.insert(paragraph,style.clone());changed+=1;}
  }
  if staged.len()>MAX_PARAGRAPH_STYLES{return Err(RichTextError::ResourceLimit);}
  self.paragraph_spans=staged.into_iter().map(|(paragraph,style)|ParagraphSpan{paragraph,style}).collect();
  Ok(changed)
 }
 pub fn clear_character_style(&mut self,range:TextRange)->Result<(),RichTextError>{self.apply_character_style(range,CharacterStyle::default())}
 pub fn clear_all_formatting(&mut self){self.character_spans.clear();self.paragraph_spans.clear();}
 pub fn replace_range(&mut self,range:TextRange,replacement:&str)->Result<(),RichTextError>{
  self.check_range(range)?;let new_length=self.body.len().saturating_sub(range.len()).saturating_add(replacement.len());if new_length>MAX_RICH_TEXT_BYTES{return Err(RichTextError::ResourceLimit);}
  let inherited=self.character_style_at(range.start)?;let start_paragraph=self.paragraph_index_at(range.start)?;let end_paragraph=self.paragraph_index_at(range.end)?;
  let removed_newlines=self.body[range.start..range.end].bytes().filter(|byte|*byte==b'\n').count() as isize;let inserted_newlines=replacement.bytes().filter(|byte|*byte==b'\n').count() as isize;let mut spans=Vec::with_capacity(self.character_spans.len()+1);
  for span in &self.character_spans{
   if span.range.end<=range.start{spans.push(span.clone());}
   else if span.range.start>=range.end{let mut shifted=span.clone();shifted.range.start=shift(shifted.range.start,range.len(),replacement.len());shifted.range.end=shift(shifted.range.end,range.len(),replacement.len());spans.push(shifted);}
   else{if span.range.start<range.start{let mut left=span.clone();left.range.end=range.start;spans.push(left);}if span.range.end>range.end{let mut right=span.clone();right.range.start=range.start+replacement.len();right.range.end=shift(span.range.end,range.len(),replacement.len());spans.push(right);}}
  }
  if !replacement.is_empty()&&!inherited.is_default(){spans.push(StyleSpan{range:TextRange{start:range.start,end:range.start+replacement.len()},style:inherited});}
  spans.sort_by_key(|span|span.range.start);let character_spans=merge_spans(spans);
  if character_spans.len()>MAX_STYLE_SPANS{return Err(RichTextError::ResourceLimit);}
  let mut paragraph_styles=Vec::with_capacity(self.paragraph_spans.len());for span in &self.paragraph_spans{
   if span.paragraph<start_paragraph{paragraph_styles.push(span.clone());}
   else if span.paragraph>end_paragraph{let mut shifted=span.clone();shifted.paragraph=shift_index(shifted.paragraph,removed_newlines,inserted_newlines);paragraph_styles.push(shifted);}
   else if span.paragraph==start_paragraph{paragraph_styles.push(span.clone());}
  }
  paragraph_styles.sort_by_key(|span|span.paragraph);
  if paragraph_styles.len()>MAX_PARAGRAPH_STYLES{return Err(RichTextError::ResourceLimit);}
  self.body.replace_range(range.start..range.end,replacement);
  self.character_spans=character_spans;
  self.paragraph_spans=paragraph_styles;
  Ok(())
 }
 pub fn insert(&mut self,offset:usize,text:&str)->Result<(),RichTextError>{self.replace_range(TextRange::new(offset,offset)?,text)}
 pub fn delete(&mut self,range:TextRange)->Result<(),RichTextError>{self.replace_range(range,"")}
 pub fn set_paragraph_style(&mut self,index:usize,style:ParagraphStyle)->Result<(),RichTextError>{style.validate()?;if index>=self.paragraph_count(){return Err(RichTextError::InvalidRange);}if let Some(existing)=self.paragraph_spans.iter_mut().find(|span|span.paragraph==index){existing.style=style;}else{if self.paragraph_spans.len()>=MAX_PARAGRAPH_STYLES{return Err(RichTextError::ResourceLimit);}self.paragraph_spans.push(ParagraphSpan{paragraph:index,style});self.paragraph_spans.sort_by_key(|span|span.paragraph);}Ok(())}
 pub fn plain_text(&self)->&str{&self.body}
}
fn shift(position:usize,removed:usize,inserted:usize)->usize{if inserted>=removed{position.saturating_add(inserted-removed)}else{position.saturating_sub(removed-inserted)}}
fn shift_index(index:usize,removed:isize,inserted:isize)->usize{(index as isize+inserted-removed).max(0) as usize}
fn merge_spans(spans:Vec<StyleSpan>)->Vec<StyleSpan>{let mut merged:Vec<StyleSpan>=Vec::with_capacity(spans.len());for span in spans{if span.range.is_empty()||span.style.is_default(){continue;}if let Some(last)=merged.last_mut(){if last.range.end==span.range.start&&last.style==span.style{last.range.end=span.range.end;continue;}}merged.push(span);}merged}
#[cfg(test)]mod tests{
 use super::*;
 fn bold()->CharacterStyle{CharacterStyle{bold:true,..CharacterStyle::default()}}
 #[test]fn plain_text_has_no_formatting_allocations(){let document=RichTextDocument::new("plain text").unwrap();assert!(document.character_spans.is_empty());assert!(document.paragraph_spans.is_empty());}
 #[test]fn applies_and_merges_adjacent_character_spans(){let mut d=RichTextDocument::new("abcdef").unwrap();d.apply_character_style(TextRange::new(0,3).unwrap(),bold()).unwrap();d.apply_character_style(TextRange::new(3,6).unwrap(),bold()).unwrap();assert_eq!(d.character_spans.len(),1);assert_eq!(d.character_spans[0].range,TextRange{start:0,end:6});}
 #[test]fn partial_style_override_splits_existing_spans(){let mut d=RichTextDocument::new("abcdef").unwrap();d.apply_character_style(TextRange::new(0,6).unwrap(),bold()).unwrap();d.apply_character_style(TextRange::new(2,4).unwrap(),CharacterStyle::default()).unwrap();assert_eq!(d.character_spans.len(),2);assert_eq!(d.runs()[1].style,CharacterStyle::default());}
 #[test]fn supports_utf8_ranges_without_splitting_characters(){let mut d=RichTextDocument::new("A🦀B").unwrap();assert_eq!(d.apply_character_style(TextRange::new(2,5).unwrap(),bold()),Err(RichTextError::InvalidRange));d.apply_character_style(TextRange::new(1,5).unwrap(),bold()).unwrap();assert_eq!(d.runs()[1].text,"🦀");}
 #[test]fn insertion_inherits_the_style_at_the_caret(){let mut d=RichTextDocument::new("hello").unwrap();d.apply_character_style(TextRange::new(0,5).unwrap(),bold()).unwrap();d.insert(2,"X").unwrap();assert_eq!(d.body,"heXllo");assert!(d.character_style_at(2).unwrap().bold);}
 #[test]fn deletion_shifts_following_style_spans(){let mut d=RichTextDocument::new("abcdef").unwrap();d.apply_character_style(TextRange::new(4,6).unwrap(),bold()).unwrap();d.delete(TextRange::new(1,4).unwrap()).unwrap();assert_eq!(d.body,"aef");assert_eq!(d.character_spans[0].range,TextRange{start:1,end:3});}
 #[test]fn replacing_a_range_preserves_left_and_right_styles(){let mut d=RichTextDocument::new("abcdef").unwrap();d.apply_character_style(TextRange::new(0,2).unwrap(),bold()).unwrap();d.apply_character_style(TextRange::new(4,6).unwrap(),bold()).unwrap();d.replace_range(TextRange::new(2,4).unwrap(),"XY").unwrap();assert_eq!(d.body,"abXYef");assert_eq!(d.character_spans.len(),2);}
 #[test]fn paragraph_styles_are_sparse_and_addressable(){let mut d=RichTextDocument::new("one\ntwo\nthree").unwrap();d.set_paragraph_style(1,ParagraphStyle{alignment:ParagraphAlignment::Center,..ParagraphStyle::default()}).unwrap();assert_eq!(d.paragraph_style_at(5).unwrap().alignment,ParagraphAlignment::Center);assert_eq!(d.paragraph_style_at(0).unwrap().alignment,ParagraphAlignment::Left);}
 #[test]fn paragraphs_are_reindexed_when_lines_are_inserted_or_removed(){let mut d=RichTextDocument::new("one\ntwo\nthree").unwrap();d.set_paragraph_style(2,ParagraphStyle{alignment:ParagraphAlignment::Right,..ParagraphStyle::default()}).unwrap();d.insert(0,"intro\n").unwrap();assert_eq!(d.paragraph_style_at(15).unwrap().alignment,ParagraphAlignment::Right);}
 #[test]fn validates_color_and_font_size_bounds(){let mut style=bold();style.foreground=Some("red".into());assert_eq!(style.validate(),Err(RichTextError::InvalidColor));style.foreground=None;style.font_size_pt=Some(f32::NAN);assert_eq!(style.validate(),Err(RichTextError::InvalidStyle));}
 #[test]fn rejects_conflicting_superscript_and_subscript(){let style=CharacterStyle{superscript:true,subscript:true,..CharacterStyle::default()};assert_eq!(style.validate(),Err(RichTextError::InvalidStyle));}
 #[test]fn paragraph_style_limit_failure_is_transactional(){
  let mut d=RichTextDocument::new("x\n".repeat(MAX_PARAGRAPH_STYLES)).unwrap();
  d.paragraph_spans=(0..MAX_PARAGRAPH_STYLES).map(|paragraph|ParagraphSpan{paragraph,style:ParagraphStyle{alignment:ParagraphAlignment::Center,..ParagraphStyle::default()}}).collect();
  let before=d.paragraph_spans.clone();
  let range=TextRange::new(d.body.len()-1,d.body.len()).unwrap();
  assert_eq!(d.apply_paragraph_style(range,ParagraphStyle{alignment:ParagraphAlignment::Right,..ParagraphStyle::default()}),Err(RichTextError::ResourceLimit));
  assert_eq!(d.paragraph_spans,before);
 }
 #[test]fn paragraph_style_range_updates_existing_and_new_entries(){
  let mut d=RichTextDocument::new("one\ntwo\nthree").unwrap();
  d.set_paragraph_style(1,ParagraphStyle{alignment:ParagraphAlignment::Center,..ParagraphStyle::default()}).unwrap();
  let changed=d.apply_paragraph_style(TextRange::new(0,d.body.len()).unwrap(),ParagraphStyle{alignment:ParagraphAlignment::Right,..ParagraphStyle::default()}).unwrap();
  assert_eq!(changed,3);
  assert_eq!(d.paragraph_spans.len(),3);
  assert!(d.paragraph_spans.iter().all(|span|span.style.alignment==ParagraphAlignment::Right));
 }
 #[test]fn rejects_paragraph_styles_outside_document(){
  let mut d=RichTextDocument::new("one\ntwo").unwrap();
  d.paragraph_spans.push(ParagraphSpan{paragraph:2,style:ParagraphStyle::default()});
  assert_eq!(d.validate(),Err(RichTextError::InvalidRange));
 }
 #[test]fn round_trip_serializes_sparse_spans(){let mut d=RichTextDocument::new("hello").unwrap();d.apply_character_style(TextRange::new(0,5).unwrap(),bold()).unwrap();let json=serde_json::to_vec(&d).unwrap();let restored:RichTextDocument=serde_json::from_slice(&json).unwrap();assert_eq!(restored,d);}
}
