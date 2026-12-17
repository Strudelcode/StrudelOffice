//! WCAG-oriented presentation accessibility checks and contrast calculations.
//! The audit is pure and bounded: it consumes compact descriptors rather than cloning slides.
pub const MAX_AUDIT_ITEMS:usize=100_000;

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Rgb{pub red:u8,pub green:u8,pub blue:u8}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Contrast{pub ratio:f64,pub passes_aa_normal:bool,pub passes_aa_large:bool,pub passes_aaa_normal:bool}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum AuditSeverity{Info,Warning,Error}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum IssueKind{MissingAlternativeText,EmptyText,LowContrast,SmallText,DuplicateReadingOrder,MissingTitle,InvalidColor}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct AccessibilityIssue{pub item_id:u64,pub kind:IssueKind,pub severity:AuditSeverity,pub message:String,pub recommendation:String}
#[derive(Debug,Clone,PartialEq)]
pub struct AccessibleItem<'a>{pub id:u64,pub text:&'a str,pub alternative_text:&'a str,pub font_size_points:f32,pub foreground:Rgb,pub background:Rgb,pub reading_order:u32,pub is_title:bool,pub is_image:bool}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum AuditError{TooManyItems,InvalidFontSize}
impl std::fmt::Display for AuditError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::TooManyItems=>"accessibility audit item limit exceeded",Self::InvalidFontSize=>"font size must be finite and non-negative"})}}
impl std::error::Error for AuditError{}
fn linear(channel:u8)->f64{let c=channel as f64/255.0;
if c<=0.04045{c/12.92}else{((c+0.055)/1.055).powf(2.4)}}
pub fn relative_luminance(color:Rgb)->f64{0.2126*linear(color.red)+0.7152*linear(color.green)+0.0722*linear(color.blue)}
pub fn contrast(foreground:Rgb,background:Rgb)->Contrast{
 let a=relative_luminance(foreground);
let b=relative_luminance(background);
let ratio=(a.max(b)+0.05)/(a.min(b)+0.05);

 Contrast{ratio,passes_aa_normal:ratio>=4.5,passes_aa_large:ratio>=3.0,passes_aaa_normal:ratio>=7.0}
}
/// Audits descriptors in O(n log n) time and O(n) output, with a hard input bound.
pub fn audit(items:&[AccessibleItem<'_>])->Result<Vec<AccessibilityIssue>,AuditError>{
 if items.len()>MAX_AUDIT_ITEMS{return Err(AuditError::TooManyItems);
}
 let mut issues=Vec::new();
let mut orders=std::collections::BTreeMap::<u32,u64>::new();
let mut has_title=false;

 for item in items{
  if !item.font_size_points.is_finite()||item.font_size_points<0.0{return Err(AuditError::InvalidFontSize);
}
  has_title|=item.is_title&&!item.text.trim().is_empty();

  if item.is_image&&item.alternative_text.trim().is_empty(){issues.push(AccessibilityIssue{item_id:item.id,kind:IssueKind::MissingAlternativeText,severity:AuditSeverity::Error,message:"Image has no alternative text.".into(),recommendation:"Add concise text describing the image's purpose.".into()});
}
  if !item.is_image&&item.text.trim().is_empty(){issues.push(AccessibilityIssue{item_id:item.id,kind:IssueKind::EmptyText,severity:AuditSeverity::Info,message:"Text object is empty.".into(),recommendation:"Remove the empty object or provide meaningful content.".into()});
}
  let c=contrast(item.foreground,item.background);

  if !c.passes_aa_normal{issues.push(AccessibilityIssue{item_id:item.id,kind:IssueKind::LowContrast,severity:if c.passes_aa_large{AuditSeverity::Warning}else{AuditSeverity::Error},message:format!("Text contrast is {:.2}:1.",c.ratio),recommendation:"Use a stronger foreground/background contrast;
 target at least 4.5:1 for normal text.".into()});
}
  if !item.text.trim().is_empty()&&item.font_size_points>0.0&&item.font_size_points<14.0{issues.push(AccessibilityIssue{item_id:item.id,kind:IssueKind::SmallText,severity:AuditSeverity::Warning,message:format!("Text is only {:.1} pt.",item.font_size_points),recommendation:"Increase text size or shorten the content.".into()});
}
  if orders.insert(item.reading_order,item.id).is_some(){issues.push(AccessibilityIssue{item_id:item.id,kind:IssueKind::DuplicateReadingOrder,severity:AuditSeverity::Warning,message:"Multiple objects share the same reading-order position.".into(),recommendation:"Assign a unique reading order matching the intended narration.".into()});
}
 }
 if !has_title{issues.push(AccessibilityIssue{item_id:0,kind:IssueKind::MissingTitle,severity:AuditSeverity::Warning,message:"Slide has no non-empty title object.".into(),recommendation:"Add a descriptive title and place it first in reading order.".into()});
}
 Ok(issues)
}
/// Builds accessibility descriptors directly from a slide model. Text color is
/// currently the suite's default dark foreground;
 per-run rich text colors are
/// not represented in the current presentation schema.
pub fn audit_slide(slide:&crate::presentation::Slide)->Result<Vec<AccessibilityIssue>,AuditError>{
 let background=parse_color(&slide.background).unwrap_or(Rgb{red:255,green:255,blue:255});

 let mut items=Vec::with_capacity(slide.objects.len().saturating_add(1));

 items.push(AccessibleItem{id:0,text:&slide.title,alternative_text:"",font_size_points:28.0,foreground:Rgb{red:24,green:24,blue:32},background,reading_order:0,is_title:true,is_image:false});

 for (index,object) in slide.objects.iter().enumerate(){
  match &object.object{
   crate::presentation::SlideObject::TextBox{text,font_size,..}=>items.push(AccessibleItem{id:object.id,text,alternative_text:"",font_size_points:*font_size,foreground:Rgb{red:24,green:24,blue:32},background,reading_order:index as u32+1,is_title:false,is_image:false}),
   crate::presentation::SlideObject::Image{alt_text,..}=>items.push(AccessibleItem{id:object.id,text:"",alternative_text:alt_text,font_size_points:0.0,foreground:Rgb{red:0,green:0,blue:0},background,reading_order:index as u32+1,is_title:false,is_image:true}),
   crate::presentation::SlideObject::Rectangle{..}|crate::presentation::SlideObject::Ellipse{..}=>{},
  }
 }
 audit(&items)
}
fn parse_color(value:&str)->Option<Rgb>{
 let hex=value.strip_prefix('#')?;
if hex.len()!=6||!hex.bytes().all(|byte|byte.is_ascii_hexdigit()){return None;
}
 let red=u8::from_str_radix(&hex[0..2],16).ok()?;
let green=u8::from_str_radix(&hex[2..4],16).ok()?;
let blue=u8::from_str_radix(&hex[4..6],16).ok()?;

 Some(Rgb{red,green,blue})
}

#[cfg(test)]
mod tests{
 use super::*;

 const BLACK:Rgb=Rgb{red:0,green:0,blue:0};
const WHITE:Rgb=Rgb{red:255,green:255,blue:255};

 #[test]fn known_wcag_contrast_values(){let c=contrast(BLACK,WHITE);
assert!((c.ratio-21.0).abs()<0.001);
assert!(c.passes_aaa_normal);
assert!(!contrast(Rgb{red:180,green:180,blue:180},WHITE).passes_aa_normal);
}
 #[test]fn audit_flags_missing_alt_and_low_contrast(){let item=AccessibleItem{id:7,text:"Chart",alternative_text:"",font_size_points:12.0,foreground:Rgb{red:190,green:190,blue:190},background:WHITE,reading_order:0,is_title:true,is_image:true};
let issues=audit(&[item]).unwrap();
assert!(issues.iter().any(|i|i.kind==IssueKind::MissingAlternativeText));
assert!(issues.iter().any(|i|i.kind==IssueKind::LowContrast));
}
 #[test]fn duplicate_reading_order_is_reported(){let a=AccessibleItem{id:1,text:"Title",alternative_text:"",font_size_points:28.0,foreground:BLACK,background:WHITE,reading_order:0,is_title:true,is_image:false};
let mut b=a.clone();
b.id=2;
let issues=audit(&[a,b]).unwrap();
assert!(issues.iter().any(|i|i.kind==IssueKind::DuplicateReadingOrder));
}
 #[test]fn missing_slide_title_is_reported(){let a=AccessibleItem{id:1,text:"Body",alternative_text:"",font_size_points:20.0,foreground:BLACK,background:WHITE,reading_order:0,is_title:false,is_image:false};
assert!(audit(&[a]).unwrap().iter().any(|i|i.kind==IssueKind::MissingTitle));
}
 #[test]fn invalid_font_size_is_rejected(){let a=AccessibleItem{id:1,text:"x",alternative_text:"",font_size_points:f32::NAN,foreground:BLACK,background:WHITE,reading_order:0,is_title:false,is_image:false};
assert_eq!(audit(&[a]),Err(AuditError::InvalidFontSize));
}
}

#[cfg(test)]
mod presentation_adapter_tests{
 use super::*;

 use crate::presentation::{Slide,SlideObject,Rect};

 #[test]fn audits_real_slide_objects_and_alt_text(){
  let mut slide=Slide::blank(1);

  slide.background="#FFFFFF".into();

  slide.add_object(Rect{x:10.0,y:10.0,width:300.0,height:200.0},SlideObject::Image{source:"chart.png".into(),alt_text:String::new()}).unwrap();

  slide.add_object(Rect{x:10.0,y:220.0,width:300.0,height:80.0},SlideObject::TextBox{text:"Summary".into(),font_size:11.0,bold:false,italic:false}).unwrap();

  let issues=audit_slide(&slide).unwrap();

  assert!(issues.iter().any(|issue|issue.kind==IssueKind::MissingAlternativeText&&issue.item_id==1));

  assert!(issues.iter().any(|issue|issue.kind==IssueKind::SmallText&&issue.item_id==2));

 }
 #[test]fn malformed_background_falls_back_to_white(){
  let mut slide=Slide::blank(2);
slide.background="invalid".into();

  assert!(audit_slide(&slide).is_ok());

 }
}
