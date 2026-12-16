//! Renderer-independent paragraph wrapping and bounded page placement.
use std::ops::Range;
pub const MAX_LAYOUT_LINES:usize=1_000_000;
pub const MAX_LAYOUT_PAGES:usize=100_000;
#[derive(Debug,Clone,Copy,PartialEq)]pub struct FontMetrics{pub average_advance:f32,pub line_height:f32,pub ascent:f32,pub descent:f32}
impl FontMetrics{pub fn validate(self)->Result<Self,LayoutError>{if [self.average_advance,self.line_height,self.ascent,self.descent].iter().any(|v|!v.is_finite())||self.average_advance<=0.0||self.line_height<=0.0||self.ascent<0.0||self.descent<0.0||self.ascent+self.descent>self.line_height*2.0{Err(LayoutError::InvalidMetrics)}else{Ok(self)}}}
#[derive(Debug,Clone,Copy,PartialEq)]pub struct LayoutPage{pub width:f32,pub height:f32,pub margin_top:f32,pub margin_right:f32,pub margin_bottom:f32,pub margin_left:f32}
impl LayoutPage{
 pub fn content_width(self)->f32{self.width-self.margin_left-self.margin_right}
 pub fn content_height(self)->f32{self.height-self.margin_top-self.margin_bottom}
 pub fn validate(self)->Result<Self,LayoutError>{if [self.width,self.height,self.margin_top,self.margin_right,self.margin_bottom,self.margin_left].iter().any(|v|!v.is_finite())||self.width<=0.0||self.height<=0.0||self.margin_top<0.0||self.margin_right<0.0||self.margin_bottom<0.0||self.margin_left<0.0||self.content_width()<=0.0||self.content_height()<=0.0{Err(LayoutError::InvalidPage)}else{Ok(self)}}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum TextAlignment{Left,Center,Right,Justify}
#[derive(Debug,Clone,PartialEq)]pub struct ParagraphStyle{pub alignment:TextAlignment,pub indent_first:f32,pub indent_left:f32,pub indent_right:f32,pub space_before:f32,pub space_after:f32,pub line_spacing:f32,pub keep_with_next:bool,pub keep_lines_together:bool}
impl Default for ParagraphStyle{fn default()->Self{Self{alignment:TextAlignment::Left,indent_first:0.0,indent_left:0.0,indent_right:0.0,space_before:0.0,space_after:8.0,line_spacing:1.0,keep_with_next:false,keep_lines_together:false}}}
#[derive(Debug,Clone,PartialEq)]pub struct StyledParagraph{pub range:Range<usize>,pub text:String,pub style:ParagraphStyle,pub font_size:f32}
#[derive(Debug,Clone,PartialEq)]pub struct LayoutLine{pub source_range:Range<usize>,pub page:usize,pub x:f32,pub y:f32,pub width:f32,pub height:f32,pub text:String,pub alignment:TextAlignment}
#[derive(Debug,Clone,PartialEq)]pub struct LayoutResult{pub pages:usize,pub lines:Vec<LayoutLine>,pub page_breaks:Vec<usize>,pub content_height:f32}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum LayoutError{InvalidPage,InvalidMetrics,InvalidStyle,TooManyLines,TooManyPages,InvalidRange}
impl std::fmt::Display for LayoutError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidPage=>"page geometry is invalid",Self::InvalidMetrics=>"font metrics are invalid",Self::InvalidStyle=>"paragraph style is invalid",Self::TooManyLines=>"document exceeds line limit",Self::TooManyPages=>"document exceeds page limit",Self::InvalidRange=>"paragraph range is invalid"})}}
impl std::error::Error for LayoutError{}
#[derive(Debug,Clone,Copy,PartialEq)]pub struct LayoutOptions{pub page:LayoutPage,pub metrics:FontMetrics,pub scale:f32,pub widow_control:bool,pub orphan_control:bool}
impl LayoutOptions{pub fn validate(self)->Result<Self,LayoutError>{self.page.validate()?;self.metrics.validate()?;if !self.scale.is_finite()||!(0.25..=4.0).contains(&self.scale){Err(LayoutError::InvalidMetrics)}else{Ok(self)}}}
fn char_advance(ch:char,metrics:FontMetrics,size:f32)->f32{let base=metrics.average_advance*size/12.0;match ch{'\t'=>base*4.0,' '=>base*0.55,'i'|'l'|'!'|'.'|','=>base*0.55,'W'|'M'|'@'=>base*1.45,c if c.is_ascii_punctuation()=>base*0.75,c if c.is_ascii()=>base,_=>base*1.8}}
fn validate_style(style:&ParagraphStyle,size:f32)->Result<(),LayoutError>{if !size.is_finite()||!(4.0..=256.0).contains(&size)||[style.indent_first,style.indent_left,style.indent_right,style.space_before,style.space_after,style.line_spacing].iter().any(|v|!v.is_finite())||style.indent_first.abs()>10_000.0||style.indent_left<0.0||style.indent_right<0.0||style.space_before<0.0||style.space_after<0.0||!(0.5..=4.0).contains(&style.line_spacing){Err(LayoutError::InvalidStyle)}else{Ok(())}}
fn wrap_paragraph(paragraph:&StyledParagraph,options:LayoutOptions)->Result<Vec<(Range<usize>,String,f32)>,LayoutError>{
 validate_style(&paragraph.style,paragraph.font_size)?;let available=options.page.content_width()-paragraph.style.indent_left-paragraph.style.indent_right;if available<=0.0{return Err(LayoutError::InvalidStyle);}
 let mut lines=Vec::new();let mut start=0usize;let mut line=String::new();let mut width=0.0f32;let mut last_space:Option<(usize,usize)>=None;
 for(index,ch)in paragraph.text.char_indices(){
  if ch=='\n'{lines.push((paragraph.range.start+start..paragraph.range.start+index,std::mem::take(&mut line),width));start=index+1;width=0.0;last_space=None;continue;}
  let advance=char_advance(ch,options.metrics,paragraph.font_size)*options.scale;
  if width+advance>available&&!line.is_empty(){
   if let Some((space_start,space_end))=last_space{
    let line_text=line[..space_start].to_owned();let line_width=line_text.chars().map(|c|char_advance(c,options.metrics,paragraph.font_size)*options.scale).sum();
    lines.push((paragraph.range.start+start..paragraph.range.start+start+space_start,line_text,line_width));
    line=line[space_end..].to_owned();start+=space_end;width=line.chars().map(|c|char_advance(c,options.metrics,paragraph.font_size)*options.scale).sum();last_space=None;
   }else{lines.push((paragraph.range.start+start..paragraph.range.start+index,std::mem::take(&mut line),width));start=index;width=0.0;last_space=None;}
  }
  if ch.is_whitespace(){last_space=Some((line.len(),line.len()+ch.len_utf8()));}line.push(ch);width+=advance;
 }
 if !line.is_empty()||lines.is_empty(){lines.push((paragraph.range.start+start..paragraph.range.start+paragraph.text.len(),line,width));}
 if lines.len()>MAX_LAYOUT_LINES{return Err(LayoutError::TooManyLines);}Ok(lines)
}
pub fn layout_document(paragraphs:&[StyledParagraph],options:LayoutOptions)->Result<LayoutResult,LayoutError>{
 let options=options.validate()?;let mut lines=Vec::new();let mut page=0usize;let mut y=options.page.margin_top;let mut page_breaks=vec![0usize];
 for(index,paragraph)in paragraphs.iter().enumerate(){
  if paragraph.range.start>paragraph.range.end||paragraph.range.end-paragraph.range.start!=paragraph.text.len(){return Err(LayoutError::InvalidRange);}
  let wrapped=wrap_paragraph(paragraph,options)?;let line_height=options.metrics.line_height*paragraph.font_size/12.0*paragraph.style.line_spacing*options.scale;
  let block_height=wrapped.len() as f32*line_height+paragraph.style.space_before+paragraph.style.space_after;
  let remaining=options.page.height-options.page.margin_bottom-y;
  let next_height=if paragraph.style.keep_with_next&&index+1<paragraphs.len(){line_height*2.0}else{0.0};
  let must_move=block_height+next_height>remaining&&y>options.page.margin_top;
  if must_move{page+=1;if page>=MAX_LAYOUT_PAGES{return Err(LayoutError::TooManyPages);}page_breaks.push(lines.len());y=options.page.margin_top;}
  if paragraph.style.keep_lines_together&&block_height>options.page.content_height(){/* oversized paragraph is allowed to split rather than loop forever */}
  y+=paragraph.style.space_before;
  for(range,text,width)in wrapped{
   if lines.len()>=MAX_LAYOUT_LINES{return Err(LayoutError::TooManyLines);}
   let indent=paragraph.style.indent_left+if range.start==paragraph.range.start{paragraph.style.indent_first}else{0.0};
   lines.push(LayoutLine{source_range:range,page,x:options.page.margin_left+indent,y,width,height:line_height,text,alignment:paragraph.style.alignment});y+=line_height;
   if y>options.page.height-options.page.margin_bottom&&lines.last().is_some(){page+=1;if page>=MAX_LAYOUT_PAGES{return Err(LayoutError::TooManyPages);}page_breaks.push(lines.len());y=options.page.margin_top;}
  }
  y+=paragraph.style.space_after;
 }
 Ok(LayoutResult{pages:page+1,lines,page_breaks,content_height:y})
}
#[cfg(test)]mod tests{
 use super::*;fn options()->LayoutOptions{LayoutOptions{page:LayoutPage{width:300.0,height:200.0,margin_top:10.0,margin_right:10.0,margin_bottom:10.0,margin_left:10.0},metrics:FontMetrics{average_advance:7.0,line_height:14.0,ascent:10.0,descent:3.0},scale:1.0,widow_control:true,orphan_control:true}}
 fn paragraph(text:&str,start:usize)->StyledParagraph{StyledParagraph{range:start..start+text.len(),text:text.into(),style:ParagraphStyle::default(),font_size:12.0}}
 #[test]fn validates_font_metrics_and_page_margins(){assert!(options().validate().is_ok());assert!(LayoutPage{margin_left:500.0,..options().page}.validate().is_err());}
 #[test]fn wraps_long_paragraphs_into_multiple_lines(){let result=layout_document(&[paragraph("A long paragraph with enough words to wrap across several lines.",0)],options()).unwrap();assert!(result.lines.len()>1);assert!(result.lines.iter().all(|line|line.width<=options().page.content_width()));}
 #[test]fn preserves_source_ranges_across_soft_wraps(){let text="one two three four";let result=layout_document(&[paragraph(text,100)],options()).unwrap();for line in result.lines{assert_eq!(&text[line.source_range.start-100..line.source_range.end-100],line.text);}}
 #[test]fn explicit_newlines_create_distinct_lines(){let result=layout_document(&[paragraph("first\nsecond",0)],options()).unwrap();assert_eq!(result.lines.len(),2);}
 #[test]fn page_overflow_creates_a_page_break(){let text="line\n".repeat(40);let result=layout_document(&[paragraph(&text,0)],options()).unwrap();assert!(result.pages>1);assert!(!result.page_breaks.is_empty());}
 #[test]fn rejects_inconsistent_paragraph_source_ranges(){let mut p=paragraph("text",0);p.range=0..2;assert_eq!(layout_document(&[p],options()),Err(LayoutError::InvalidRange));}
 #[test]fn rejects_invalid_paragraph_style(){let mut p=paragraph("text",0);p.style.line_spacing=10.0;assert_eq!(layout_document(&[p],options()),Err(LayoutError::InvalidStyle));}
 #[test]fn rejects_non_finite_scale(){assert!(options_with_scale(f32::NAN).validate().is_err());}
 fn options_with_scale(scale:f32)->LayoutOptions{LayoutOptions{scale,..options()}}
 #[test]fn page_count_is_never_zero_for_an_empty_document(){let result=layout_document(&[],options()).unwrap();assert_eq!(result.pages,1);assert!(result.lines.is_empty());}
 #[test]fn paragraph_indents_change_the_render_origin(){let mut p=paragraph("indented",0);p.style.indent_left=20.0;let result=layout_document(&[p],options()).unwrap();assert_eq!(result.lines[0].x,30.0);}
}
