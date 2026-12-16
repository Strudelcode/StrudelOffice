//! Safe, bounded SVG export for a single presentation slide.
use crate::presentation::{Presentation, Slide, SlideObject};
use std::{io::Write,path::Path};
pub const MAX_SVG_BYTES:u64=64*1024*1024;
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum SvgExportError{InvalidSlide,InvalidColor,TooLarge,Storage(String)}
impl std::fmt::Display for SvgExportError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidSlide=>"slide index or geometry is invalid",Self::InvalidColor=>"slide contains an invalid color",Self::TooLarge=>"SVG export exceeds the configured size limit",Self::Storage(message)=>message})}}
impl std::error::Error for SvgExportError{}
fn escape_xml(value:&str)->String{let mut output=String::with_capacity(value.len());for c in value.chars(){match c{'&'=>output.push_str("&amp;"),'<'=>output.push_str("&lt;"),'>'=>output.push_str("&gt;"),'"'=>output.push_str("&quot;"),'\''=>output.push_str("&apos;"),c if c.is_control()&&c!='\n'&&c!='\t'=>{},c=>output.push(c)}}output}
fn valid_color(value:&str)->bool{value.len()==7&&value.starts_with('#')&&value[1..].bytes().all(|byte|byte.is_ascii_hexdigit())}
fn safe_image_reference(value:&str)->Option<String>{let value=value.trim();if value.is_empty()||value.len()>4096||value.chars().any(char::is_control){return None;}let lower=value.to_ascii_lowercase();if lower.starts_with("javascript:")||lower.starts_with("data:")||lower.starts_with("vbscript:"){return None;}if lower.starts_with("http://")||lower.starts_with("https://")||lower.starts_with("file://")||!value.contains(':'){Some(value.into())}else{None}}
fn text_element(output:&mut String,x:f32,y:f32,text:&str,size:f32,bold:bool,italic:bool){output.push_str(&format!("<text x=\"{x}\" y=\"{y}\" font-family=\"Arial,sans-serif\" font-size=\"{size}\" font-weight=\"{}\" font-style=\"{}\" fill=\"#171717\">{}</text>\n",if bold{"700"}else{"400"},if italic{"italic"}else{"normal"},escape_xml(text)));}
pub fn render_slide(slide:&Slide,width:f32,height:f32)->Result<String,SvgExportError>{
 if !width.is_finite()||!height.is_finite()||!(50.0..=100_000.0).contains(&width)||!(50.0..=100_000.0).contains(&height){return Err(SvgExportError::InvalidSlide);}
 if !valid_color(&slide.background){return Err(SvgExportError::InvalidColor);}
 let mut svg=format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">\n<rect width=\"100%\" height=\"100%\" fill=\"{}\"/><title>{}</title>\n",slide.background,escape_xml(&slide.title));
 for positioned in &slide.objects{let b=positioned.bounds;if ![b.x,b.y,b.width,b.height].iter().all(|v|v.is_finite())||b.width<=0.0||b.height<=0.0{return Err(SvgExportError::InvalidSlide);}
 match &positioned.object{
  SlideObject::TextBox{text,font_size,bold,italic}=>{if !font_size.is_finite()||!(4.0..=256.0).contains(font_size){return Err(SvgExportError::InvalidSlide);}let line_height=font_size*1.25;for(i,line)in text.split('\n').enumerate(){let y=b.y+font_size+i as f32*line_height;if y>b.y+b.height+line_height{break;}text_element(&mut svg,b.x,y,line,*font_size,*bold,*italic);}},
  SlideObject::Rectangle{fill,outline,outline_width}=>{if !valid_color(fill)||!valid_color(outline)||!outline_width.is_finite()||!(0.0..=64.0).contains(outline_width){return Err(SvgExportError::InvalidColor);}svg.push_str(&format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\"/>\n",b.x,b.y,b.width,b.height,fill,outline,outline_width));},
  SlideObject::Ellipse{fill,outline,outline_width}=>{if !valid_color(fill)||!valid_color(outline)||!outline_width.is_finite()||!(0.0..=64.0).contains(outline_width){return Err(SvgExportError::InvalidColor);}svg.push_str(&format!("<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\"/>\n",b.x+b.width/2.0,b.y+b.height/2.0,b.width/2.0,b.height/2.0,fill,outline,outline_width));},
  SlideObject::Image{source,alt_text}=>if let Some(reference)=safe_image_reference(source){let escaped=escape_xml(&reference);svg.push_str(&format!("<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" href=\"{}\" xlink:href=\"{}\" preserveAspectRatio=\"xMidYMid meet\"><title>{}</title></image>\n",b.x,b.y,b.width,b.height,escaped,escaped,escape_xml(alt_text)));}else{svg.push_str(&format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#F1F3F5\" stroke=\"#A0A7B0\"/><text x=\"{}\" y=\"{}\" font-size=\"12\" fill=\"#59616B\">{}</text>\n",b.x,b.y,b.width,b.height,b.x+8.0,b.y+20.0,escape_xml(alt_text)));},
 }}
 svg.push_str("</svg>");if svg.len() as u64>MAX_SVG_BYTES{return Err(SvgExportError::TooLarge);}Ok(svg)
}
pub fn render_presentation(presentation:&Presentation)->Result<Vec<String>,SvgExportError>{presentation.slides.iter().map(|slide|render_slide(slide,presentation.page_size.width,presentation.page_size.height)).collect()}
pub fn export_slide(presentation:&Presentation,index:usize,path:&Path)->Result<(),SvgExportError>{
 let slide=presentation.slides.get(index).ok_or(SvgExportError::InvalidSlide)?;let svg=render_slide(slide,presentation.page_size.width,presentation.page_size.height)?;
 office_ui::files::DocumentFileService::write_atomic_with_limit(path,MAX_SVG_BYTES,|writer|writer.write_all(svg.as_bytes())).map_err(|error|match error{office_ui::files::DocumentFileError::TooLarge{..}=>SvgExportError::TooLarge,other=>SvgExportError::Storage(other.to_string())})
}
#[cfg(test)]mod tests{
 use super::*;use crate::presentation::{Rect,Slide};
 fn sample()->Slide{let mut s=Slide::blank(1);s.title="Launch <plan>".into();s.add_object(Rect{x:20.0,y:30.0,width:300.0,height:80.0},SlideObject::TextBox{text:"Hello & welcome\nSecond line".into(),font_size:24.0,bold:true,italic:false}).unwrap();s.add_object(Rect{x:20.0,y:140.0,width:100.0,height:60.0},SlideObject::Rectangle{fill:"#FFFFFF".into(),outline:"#000000".into(),outline_width:2.0}).unwrap();s}
 #[test]fn xml_text_is_escaped(){let svg=render_slide(&sample(),1280.0,720.0).unwrap();assert!(svg.contains("Launch &lt;plan&gt;"));assert!(svg.contains("Hello &amp; welcome"));assert!(!svg.contains("Hello & welcome"));}
 #[test]fn line_breaks_remain_separate_svg_text_nodes(){let svg=render_slide(&sample(),1280.0,720.0).unwrap();assert!(svg.contains("Second line"));}
 #[test]fn rejects_invalid_page_geometry(){assert_eq!(render_slide(&sample(),f32::NAN,720.0),Err(SvgExportError::InvalidSlide));}
 #[test]fn rejects_invalid_background_color(){let mut s=sample();s.background="url(javascript:alert(1))".into();assert_eq!(render_slide(&s,1280.0,720.0),Err(SvgExportError::InvalidColor));}
 #[test]fn rejects_non_finite_object_geometry(){let mut s=sample();s.objects[0].bounds.x=f32::INFINITY;assert_eq!(render_slide(&s,1280.0,720.0),Err(SvgExportError::InvalidSlide));}
 #[test]fn unsafe_image_protocol_becomes_safe_placeholder(){let mut s=Slide::blank(1);s.add_object(Rect{x:0.0,y:0.0,width:100.0,height:100.0},SlideObject::Image{source:"javascript:alert(1)".into(),alt_text:"Image".into()}).unwrap();let svg=render_slide(&s,1280.0,720.0).unwrap();assert!(!svg.contains("javascript:"));assert!(svg.contains("Image"));}
 #[test]fn local_and_https_image_references_are_preserved(){let mut s=Slide::blank(1);for source in ["images/photo.png","https://example.com/image.png"]{s.add_object(Rect{x:0.0,y:0.0,width:100.0,height:100.0},SlideObject::Image{source:source.into(),alt_text:"Photo".into()}).unwrap();}let svg=render_slide(&s,1280.0,720.0).unwrap();assert!(svg.contains("images/photo.png"));assert!(svg.contains("https://example.com/image.png"));}
 #[test]fn export_replaces_existing_file_atomically(){let dir=tempfile::tempdir().unwrap();let path=dir.path().join("slide.svg");std::fs::write(&path,"old").unwrap();export_slide(&Presentation::default(),0,&path).unwrap();assert!(std::fs::read_to_string(path).unwrap().starts_with("<?xml"));}
 #[test]fn missing_slide_is_rejected(){assert_eq!(export_slide(&Presentation::default(),10,Path::new("unused.svg")),Err(SvgExportError::InvalidSlide));}
}
