//! Validated output profiles and deterministic slide export planning.
use crate::presentation::{Presentation, SlideObject};

pub const MAX_EXPORT_PIXELS:u64=268_435_456;

pub const MAX_EXPORT_BYTES:u64=2_000_000_000;

#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum ExportFormat{Png,Jpeg,Svg,Pdf,WebPresentation}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum ExportQuality{Draft,Standard,High,Print}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum ColorMode{Rgb,Grayscale}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum PageRange{All,Current,Selection{first:usize,last:usize}}
#[derive(Debug,Clone,Copy,PartialEq)]pub struct ExportProfile{pub format:ExportFormat,pub quality:ExportQuality,pub color_mode:ColorMode,pub scale:f32,pub transparent_background:bool,pub include_notes:bool,pub range:PageRange,pub jpeg_quality:u8}
impl Default for ExportProfile{fn default()->Self{Self{format:ExportFormat::Png,quality:ExportQuality::Standard,color_mode:ColorMode::Rgb,scale:1.0,transparent_background:false,include_notes:false,range:PageRange::All,jpeg_quality:90}}}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum ExportError{InvalidScale,InvalidRange,UnsupportedOption,ResourceLimit,InvalidPresentation}
impl std::fmt::Display for ExportError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidScale=>"export scale is invalid",Self::InvalidRange=>"export page range is invalid",Self::UnsupportedOption=>"export option is unsupported by this format",Self::ResourceLimit=>"estimated export exceeds resource limits",Self::InvalidPresentation=>"presentation has no slides or invalid dimensions"})}}
impl std::error::Error for ExportError{}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct ExportPage{pub slide_index:usize,pub width:u32,pub height:u32,pub include_notes:bool}
#[derive(Debug,Clone,PartialEq)]pub struct ExportPlan{pub format:ExportFormat,pub quality:ExportQuality,pub color_mode:ColorMode,pub pages:Vec<ExportPage>,pub estimated_pixels:u64,pub estimated_bytes:u64,pub warnings:Vec<String>}
impl ExportProfile{
 pub fn validate(&self)->Result<(),ExportError>{if !self.scale.is_finite()||!(0.1..=8.0).contains(&self.scale){return Err(ExportError::InvalidScale);
}if self.format==ExportFormat::Jpeg&&(self.jpeg_quality==0||self.jpeg_quality>100){return Err(ExportError::UnsupportedOption);
}if self.transparent_background&&!matches!(self.format,ExportFormat::Png|ExportFormat::Svg){return Err(ExportError::UnsupportedOption);
}if self.include_notes&&matches!(self.format,ExportFormat::Jpeg|ExportFormat::Png|ExportFormat::Svg){return Err(ExportError::UnsupportedOption);
}Ok(())}
 pub fn plan(&self,presentation:&Presentation,current_slide:usize,selection:Option<&[usize]>)->Result<ExportPlan,ExportError>{
  self.validate()?;
let size=presentation.page_size;
if presentation.slides.is_empty()||!size.width.is_finite()||!size.height.is_finite()||size.width<=0.0||size.height<=0.0{return Err(ExportError::InvalidPresentation);
}
  let indices:Vec<usize>=match self.range{PageRange::All=>(0..presentation.slides.len()).collect(),PageRange::Current=>vec![current_slide],PageRange::Selection{first,last}=>{if first>last||last>=presentation.slides.len(){return Err(ExportError::InvalidRange);
}(first..=last).collect()}};

  if indices.is_empty()||indices.iter().any(|i|*i>=presentation.slides.len()){return Err(ExportError::InvalidRange);
}
  let factor=self.scale;
let width=(size.width*factor).ceil();
let height=(size.height*factor).ceil();
if width>u32::MAX as f32||height>u32::MAX as f32{return Err(ExportError::ResourceLimit);
}let width=width as u32;
let height=height as u32;

  let pixels=(width as u64).checked_mul(height as u64).and_then(|p|p.checked_mul(indices.len()as u64)).ok_or(ExportError::ResourceLimit)?;
if pixels>MAX_EXPORT_PIXELS{return Err(ExportError::ResourceLimit);
}
  let bytes_per_pixel=match self.format{ExportFormat::Jpeg=>2,ExportFormat::Png=>4,ExportFormat::Svg=>1,ExportFormat::Pdf=>3,ExportFormat::WebPresentation=>1};
let estimated_bytes=pixels.checked_mul(bytes_per_pixel).ok_or(ExportError::ResourceLimit)?;
if estimated_bytes>MAX_EXPORT_BYTES{return Err(ExportError::ResourceLimit);
}
  let pages=indices.iter().map(|index|ExportPage{slide_index:*index,width,height,include_notes:self.include_notes}).collect();

  let mut warnings=Vec::new();
if self.quality==ExportQuality::Draft{warnings.push("Draft quality may reduce image fidelity.".into());
}if self.color_mode==ColorMode::Grayscale{warnings.push("Colors will be converted to grayscale by the renderer.".into());
}
  if let Some(selected)=selection{if selected.iter().any(|i|!indices.contains(i)){warnings.push("The supplied object selection includes items outside the exported slide range.".into());
}}
  Ok(ExportPlan{format:self.format,quality:self.quality,color_mode:self.color_mode,pages,estimated_pixels:pixels,estimated_bytes,warnings})
 }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum ObjectExportKind{Text,VectorShape,RasterImage}
#[derive(Debug,Clone,PartialEq)]pub struct SlideExportAudit{pub slide_index:usize,pub object_count:usize,pub text_objects:usize,pub vector_objects:usize,pub raster_images:usize,pub missing_alt_text:usize,pub oversized_objects:usize}
pub fn audit_export(presentation:&Presentation,slide_index:usize)->Result<SlideExportAudit,ExportError>{
 let slide=presentation.slides.get(slide_index).ok_or(ExportError::InvalidRange)?;
let mut result=SlideExportAudit{slide_index,object_count:slide.objects.len(),text_objects:0,vector_objects:0,raster_images:0,missing_alt_text:0,oversized_objects:0};

 for item in &slide.objects{if item.bounds.width>presentation.page_size.width*4.0||item.bounds.height>presentation.page_size.height*4.0{result.oversized_objects+=1;
}match &item.object{SlideObject::TextBox{..}=>result.text_objects+=1,SlideObject::Rectangle{..}|SlideObject::Ellipse{..}=>result.vector_objects+=1,SlideObject::Image{alt_text,..}=>{result.raster_images+=1;
if alt_text.trim().is_empty(){result.missing_alt_text+=1;
}}}}
 Ok(result)
}
#[cfg(test)]mod tests{
 use super::*;
use crate::presentation::{Presentation,Rect,SlideObject};

 fn deck()->Presentation{let mut p=Presentation::default();
let s=p.slides[0].id;
p.slides[0].add_object(Rect{x:0.0,y:0.0,width:100.0,height:50.0},SlideObject::Image{source:"image.png".into(),alt_text:String::new()}).unwrap();
p.slides[0].add_object(Rect{x:10.0,y:10.0,width:20.0,height:20.0},SlideObject::TextBox{text:"Hello".into(),font_size:24.0,bold:false,italic:false}).unwrap();
let _=s;
p}
 #[test]fn plans_all_slides_with_scaled_dimensions(){let p=deck();
let plan=ExportProfile{scale:2.0,..ExportProfile::default()}.plan(&p,0,None).unwrap();
assert_eq!(plan.pages[0].width,2560);
assert_eq!(plan.pages[0].height,1440);
}
 #[test]fn rejects_transparent_jpeg_and_notes_in_raster_images(){let p=deck();
assert_eq!(ExportProfile{format:ExportFormat::Jpeg,transparent_background:true,..ExportProfile::default()}.plan(&p,0,None),Err(ExportError::UnsupportedOption));
assert_eq!(ExportProfile{include_notes:true,..ExportProfile::default()}.plan(&p,0,None),Err(ExportError::UnsupportedOption));
}
 #[test]fn selection_range_is_validated(){let p=deck();
assert_eq!(ExportProfile{range:PageRange::Selection{first:1,last:9},..ExportProfile::default()}.plan(&p,0,None),Err(ExportError::InvalidRange));
}
 #[test]fn pixel_budget_prevents_huge_exports(){let mut p=deck();
p.page_size=crate::presentation::Size{width:10_000.0,height:10_000.0};
assert_eq!(ExportProfile{scale:8.0,..ExportProfile::default()}.plan(&p,0,None),Err(ExportError::ResourceLimit));
}
 #[test]fn audits_alt_text_and_object_categories(){let p=deck();
let audit=audit_export(&p,0).unwrap();
assert_eq!(audit.object_count,2);
assert_eq!(audit.missing_alt_text,1);
assert_eq!(audit.text_objects,1);
}
}
