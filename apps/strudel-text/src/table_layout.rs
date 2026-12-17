//! Deterministic page layout for StrudelText tables.
//!
//! The layout layer consumes the table model and emits renderer-neutral geometry.
//! It deliberately performs no font I/O and keeps measurement bounded so a large
//! imported table cannot monopolize the editor thread.
use crate::tables::{CellAlignment,CellVerticalAlignment,DocumentTable,TableBorder,TableCell,TableError};

pub const MAX_LAYOUT_PAGES:usize=10_000;

pub const MAX_LAYOUT_ROWS:usize=MAX_LAYOUT_PAGES*5_000;

pub const MAX_LAYOUT_TEXT_BYTES:usize=8*1024*1024;

pub const MAX_CELL_LINES:usize=20_000;

#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Insets{pub top:f32,pub right:f32,pub bottom:f32,pub left:f32}
impl Default for Insets{fn default()->Self{Self{top:4.0,right:6.0,bottom:4.0,left:6.0}}}
impl Insets{
 pub fn validate(self)->Result<Self,TableLayoutError>{
  if [self.top,self.right,self.bottom,self.left].iter().any(|v|!v.is_finite()||*v<0.0||*v>100.0){return Err(TableLayoutError::InvalidOptions);
}
  Ok(self)
 }
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct TableLayoutOptions{
 pub page_width:f32,pub page_height:f32,pub margin_left:f32,pub margin_right:f32,
 pub margin_top:f32,pub margin_bottom:f32,pub cell_padding:Insets,
 pub font_size:f32,pub line_height:f32,pub minimum_row_height:f32,
 pub allow_row_split:bool,pub repeat_header:bool,pub keep_header_with_row:bool,
 pub default_column_width:f32,pub minimum_column_width:f32,pub maximum_column_width:f32,
 pub border_width:f32,
}
impl Default for TableLayoutOptions{fn default()->Self{Self{
 page_width:612.0,page_height:792.0,margin_left:54.0,margin_right:54.0,
 margin_top:54.0,margin_bottom:54.0,cell_padding:Insets::default(),
 font_size:10.0,line_height:13.0,minimum_row_height:20.0,
 allow_row_split:true,repeat_header:true,keep_header_with_row:true,
 default_column_width:96.0,minimum_column_width:24.0,maximum_column_width:720.0,border_width:0.5,
}}}
impl TableLayoutOptions{
 pub fn validate(self)->Result<Self,TableLayoutError>{
  let values=[self.page_width,self.page_height,self.margin_left,self.margin_right,self.margin_top,self.margin_bottom,self.font_size,self.line_height,self.minimum_row_height,self.default_column_width,self.minimum_column_width,self.maximum_column_width,self.border_width];

  if values.iter().any(|v|!v.is_finite())||self.page_width<=0.0||self.page_height<=0.0||self.margin_left<0.0||self.margin_right<0.0||self.margin_top<0.0||self.margin_bottom<0.0||self.font_size<=0.0||self.line_height<=0.0||self.minimum_row_height<=0.0||self.minimum_column_width<=0.0||self.maximum_column_width<self.minimum_column_width||self.default_column_width<=0.0||self.border_width<0.0||self.border_width>10.0{return Err(TableLayoutError::InvalidOptions);
}
  self.cell_padding.validate()?;

  if self.available_width()<=0.0||self.available_height()<=0.0{return Err(TableLayoutError::NoPageArea);
}
  Ok(self)
 }
 pub fn available_width(self)->f32{self.page_width-self.margin_left-self.margin_right}
 pub fn available_height(self)->f32{self.page_height-self.margin_top-self.margin_bottom}
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum TableLayoutError{InvalidOptions,NoPageArea,InvalidTable,ResourceLimit,TextTooLarge,UnrenderableRow}
impl std::fmt::Display for TableLayoutError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidOptions=>"table layout options are invalid",Self::NoPageArea=>"page has no usable content area",Self::InvalidTable=>"table model failed validation",Self::ResourceLimit=>"table layout exceeds configured resource limits",Self::TextTooLarge=>"table text exceeds the layout limit",Self::UnrenderableRow=>"a row cannot fit within the available page area"})}}
impl std::error::Error for TableLayoutError{}
impl From<TableError> for TableLayoutError{fn from(_:TableError)->Self{Self::InvalidTable}}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct LayoutRect{pub x:f32,pub y:f32,pub width:f32,pub height:f32}
impl LayoutRect{pub fn right(self)->f32{self.x+self.width}pub fn bottom(self)->f32{self.y+self.height}}
#[derive(Debug,Clone,PartialEq)]
pub struct LaidOutCell{pub row:usize,pub column:usize,pub bounds:LayoutRect,pub content_bounds:LayoutRect,pub line_count:usize,pub vertical_offset:f32,pub horizontal_alignment:CellAlignment,pub vertical_alignment:CellVerticalAlignment,pub border:TableBorder,pub is_merged_anchor:bool}
#[derive(Debug,Clone,PartialEq)]
pub struct LaidOutRow{pub source_row:usize,pub page_index:usize,pub fragment_index:usize,pub bounds:LayoutRect,pub cells:Vec<LaidOutCell>,pub repeated_header:bool,pub continues_before:bool,pub continues_after:bool}
#[derive(Debug,Clone,PartialEq)]
pub struct TablePage{pub index:usize,pub rows:Vec<LaidOutRow>,pub used_height:f32,pub repeated_header_rows:usize}
#[derive(Debug,Clone,PartialEq)]
pub struct TableLayout{pub column_widths:Vec<f32>,pub row_heights:Vec<f32>,pub pages:Vec<TablePage>,pub total_height:f32,pub warnings:Vec<String>}
#[derive(Debug,Clone,Copy,PartialEq)]
struct RowFragment{source_row:usize,offset:f32,height:f32,continues_before:bool,continues_after:bool}
fn glyph_width(ch:char,font_size:f32)->f32{
 if ch.is_ascii_whitespace(){font_size*0.28}
 else if ch.is_ascii_punctuation(){font_size*0.34}
 else if ch.is_ascii(){font_size*0.52}
 else if ch.is_alphanumeric(){font_size*0.58}
 else{font_size}
}
fn measured_line_width(text:&str,font_size:f32)->f32{text.chars().map(|ch|glyph_width(ch,font_size)).sum()}
fn wrap_text(text:&str,width:f32,font_size:f32)->Result<usize,TableLayoutError>{
 if text.len()>MAX_LAYOUT_TEXT_BYTES{return Err(TableLayoutError::TextTooLarge);
}
 if width<=0.0{return Err(TableLayoutError::InvalidOptions);
}
 let mut lines=0usize;

 for paragraph in text.split('\n'){
  if paragraph.is_empty(){lines=lines.saturating_add(1);
continue;
}
  let mut current=0.0f32;
let mut has_word=false;

  for word in paragraph.split_whitespace(){
   let word_width=measured_line_width(word,font_size);

   if word_width>width{
    if has_word{lines+=1;
current=0.0;
has_word=false;
}
    let mut fragment=0.0f32;

    for ch in word.chars(){let w=glyph_width(ch,font_size);
if fragment+w>width&&fragment>0.0{lines+=1;
fragment=0.0;
}fragment+=w;
}
    lines+=1;
current=0.0;
has_word=false;

   }else{
    let space=if has_word{font_size*0.28}else{0.0};

    if has_word&&current+space+word_width>width{lines+=1;
current=word_width;
}else{current+=space+word_width;
}
    has_word=true;

   }
   if lines>MAX_CELL_LINES{return Err(TableLayoutError::ResourceLimit);
}
  }
  if has_word||paragraph.is_empty(){lines+=1;
}
 }
 Ok(lines.max(1))
}
fn cell_text_height(cell:&TableCell,width:f32,options:TableLayoutOptions)->Result<(usize,f32),TableLayoutError>{
 let inner=(width-options.cell_padding.left-options.cell_padding.right).max(1.0);

 let lines=wrap_text(&cell.text,inner,options.font_size)?;

 let content=lines as f32*options.line_height;

 Ok((lines,(content+options.cell_padding.top+options.cell_padding.bottom).max(options.minimum_row_height)))
}
fn distribute_columns(table:&DocumentTable,options:TableLayoutOptions)->Result<Vec<f32>,TableLayoutError>{
 let count=table.column_count();
if count==0{return Err(TableLayoutError::InvalidTable);
}
 let available=options.available_width();
let mut widths=Vec::with_capacity(count);

 for index in 0..count{let requested=table.column_widths.get(index).copied().unwrap_or(options.default_column_width);
if !requested.is_finite()||requested<=0.0{return Err(TableLayoutError::InvalidTable);
}widths.push(requested.clamp(options.minimum_column_width,options.maximum_column_width));
}
 let total: f32=widths.iter().sum();

 if total>available{let factor=available/total;
for width in &mut widths{*width=(*width*factor).max(options.minimum_column_width);
}}
 let adjusted: f32=widths.iter().sum();

 if adjusted>available{
  let overflow=adjusted-available;

  let flexible=widths.iter().map(|w|(*w-options.minimum_column_width).max(0.0)).sum::<f32>();

  if flexible>0.0{for width in &mut widths{let reducible=(*width-options.minimum_column_width).max(0.0);
*width-=overflow*reducible/flexible;
}}
 }
 Ok(widths)
}
fn measure_rows(table:&DocumentTable,widths:&[f32],options:TableLayoutOptions)->Result<Vec<f32>,TableLayoutError>{
 let mut heights=vec![options.minimum_row_height;
table.row_count()];

 for(row_index,row)in table.rows.iter().enumerate(){
  for(column,cell)in row.iter().enumerate(){
   if cell.covered_by.is_some(){continue;
}
   let span=cell.column_span.max(1)as usize;

   let end=(column+span).min(widths.len());

   let width=widths[column..end].iter().sum::<f32>();

   let(_,height)=cell_text_height(cell,width,options)?;

   if cell.row_span<=1{heights[row_index]=heights[row_index].max(height);
}
  }
 }
 Ok(heights)
}
fn split_rows(heights:&[f32],available:f32,allow_split:bool)->Result<Vec<Vec<RowFragment>>,TableLayoutError>{
 let mut pages=vec![Vec::new()];
let mut used=0.0f32;

 for(index,height)in heights.iter().copied().enumerate(){
  if height<=available-used{pages.last_mut().unwrap().push(RowFragment{source_row:index,offset:0.0,height,continues_before:false,continues_after:false});
used+=height;
continue;
}
  if height<=available{
   pages.push(Vec::new());
used=0.0;
pages.last_mut().unwrap().push(RowFragment{source_row:index,offset:0.0,height,continues_before:false,continues_after:false});
used=height;
continue;

  }
  if !allow_split{return Err(TableLayoutError::UnrenderableRow);
}
  let mut offset=0.0f32;
let mut remaining=height;
let mut first=true;

  while remaining>0.0{
   if used>=available{pages.push(Vec::new());
used=0.0;
}
   let portion=remaining.min(available-used);

   if portion<=0.0{return Err(TableLayoutError::UnrenderableRow);
}
   pages.last_mut().unwrap().push(RowFragment{source_row:index,offset,height:portion,continues_before:!first,continues_after:remaining>portion});

   offset+=portion;
remaining-=portion;
used+=portion;
first=false;

  }
 }
 Ok(pages)
}
fn row_cell_layout(table:&DocumentTable,row_index:usize,widths:&[f32],height:f32,y:f32,options:TableLayoutOptions)->Result<Vec<LaidOutCell>,TableLayoutError>{
 let mut cells=Vec::new();
let mut x=options.margin_left;

 for(column,cell)in table.rows[row_index].iter().enumerate(){
  let width=widths[column];
if cell.covered_by.is_some(){x+=width;
continue;
}
  let span=cell.column_span.max(1)as usize;
let end=(column+span).min(widths.len());
let cell_width=widths[column..end].iter().sum::<f32>();

  let row_span=cell.row_span.max(1)as usize;
let cell_height=(row_index..(row_index+row_span).min(table.row_count())).map(|r|height.max(0.0)).sum::<f32>();

  let(lines,content_height)=cell_text_height(cell,cell_width,options)?;

  let vertical_space=(cell_height-content_height).max(0.0);

  let vertical_offset=match cell.style.vertical{CellVerticalAlignment::Top=>0.0,CellVerticalAlignment::Center=>vertical_space/2.0,CellVerticalAlignment::Bottom=>vertical_space};

  let bounds=LayoutRect{x,y,width:cell_width,height:cell_height};

  let content_bounds=LayoutRect{x:x+options.cell_padding.left,y:y+options.cell_padding.top+vertical_offset,width:(cell_width-options.cell_padding.left-options.cell_padding.right).max(0.0),height:content_height};

  cells.push(LaidOutCell{row:row_index,column,bounds,content_bounds,line_count:lines,vertical_offset,horizontal_alignment:cell.style.horizontal,vertical_alignment:cell.style.vertical,border:cell.style.border,is_merged_anchor:span>1||row_span>1});

  x+=width;

 }
 Ok(cells)
}
pub fn layout_table(table:&DocumentTable,options:TableLayoutOptions)->Result<TableLayout,TableLayoutError>{
 let options=options.validate()?;
table.validate()?;
if table.row_count()>MAX_LAYOUT_ROWS||table.total_text_bytes()>MAX_LAYOUT_TEXT_BYTES{return Err(TableLayoutError::ResourceLimit);
}
 let widths=distribute_columns(table,options)?;
let heights=measure_rows(table,&widths,options)?;
let fragments=split_rows(&heights,options.available_height(),options.allow_row_split)?;

 if fragments.len()>MAX_LAYOUT_PAGES{return Err(TableLayoutError::ResourceLimit);
}
 let mut pages=Vec::with_capacity(fragments.len());
let mut total_height=0.0f32;

 for(page_index,items)in fragments.iter().enumerate(){
  let mut y=options.margin_top;
let mut rows=Vec::new();
let mut repeated=0usize;

  if page_index>0&&options.repeat_header&&table.repeat_header{
   for header in 0..table.header_rows.min(table.row_count()){
    let height=heights[header];
if y+height>options.page_height-options.margin_bottom{break;
}
    let cells=row_cell_layout(table,header,&widths,height,y,options)?;

    rows.push(LaidOutRow{source_row:header,page_index,fragment_index:0,bounds:LayoutRect{x:options.margin_left,y,width:options.available_width(),height},cells,repeated_header:true,continues_before:false,continues_after:false});

    y+=height;
repeated+=1;

   }
  }
  for fragment in items{
   let cells=row_cell_layout(table,fragment.source_row,&widths,fragment.height,y,options)?;

   rows.push(LaidOutRow{source_row:fragment.source_row,page_index,fragment_index:rows.iter().filter(|r|r.source_row==fragment.source_row&&!r.repeated_header).count(),bounds:LayoutRect{x:options.margin_left,y,width:options.available_width(),height:fragment.height},cells,repeated_header:false,continues_before:fragment.continues_before,continues_after:fragment.continues_after});

   y+=fragment.height;
total_height+=fragment.height;

  }
  pages.push(TablePage{index:page_index,rows,used_height:y-options.margin_top,repeated_header_rows:repeated});

 }
 let mut warnings=Vec::new();
if table.header_rows>0&&!table.repeat_header{warnings.push("Header rows are not repeated on continuation pages.".into());
}
 if pages.len()>1&&!options.repeat_header{warnings.push("Continuation pages start without repeated header rows.".into());
}
 Ok(TableLayout{column_widths:widths,row_heights:heights,pages,total_height,warnings})
}
#[cfg(test)]
mod tests{
 use super::*;
use crate::tables::DocumentTable;

 fn table(rows:usize,columns:usize)->DocumentTable{DocumentTable::new(1,0,rows,columns).unwrap()}
 #[test]fn distributes_columns_within_page_width(){let t=table(2,3);
let result=layout_table(&t,TableLayoutOptions::default()).unwrap();
assert!(result.column_widths.iter().sum::<f32>()<=TableLayoutOptions::default().available_width()+0.1);
}
 #[test]fn row_height_grows_for_wrapped_content(){let mut t=table(1,1);
t.set_column_width(0,40.0).unwrap();
t.set_text(0,0,"a very long sentence that wraps into several lines".into()).unwrap();
let result=layout_table(&t,TableLayoutOptions::default()).unwrap();
assert!(result.row_heights[0]>TableLayoutOptions::default().minimum_row_height);
}
 #[test]fn paginates_long_tables_and_repeats_headers(){let mut t=table(40,2);
t.set_header_rows(1).unwrap();
t.repeat_header=true;
let options=TableLayoutOptions{page_height:180.0,margin_top:20.0,margin_bottom:20.0,..Default::default()};
let result=layout_table(&t,options).unwrap();
assert!(result.pages.len()>1);
assert!(result.pages[1].repeated_header_rows>0);
}
 #[test]fn splits_a_row_that_exceeds_page_height(){let mut t=table(1,1);
t.set_text(0,0,"word ".repeat(2_000)).unwrap();
let options=TableLayoutOptions{page_width:100.0,page_height:120.0,margin_left:5.0,margin_right:5.0,margin_top:5.0,margin_bottom:5.0,..Default::default()};
let result=layout_table(&t,options).unwrap();
assert!(result.pages.len()>1);
assert!(result.pages[1].rows[0].continues_before);
}
 #[test]fn refuses_unsplittable_overheight_rows(){let t=table(1,1);
let options=TableLayoutOptions{page_height:10.0,margin_top:0.0,margin_bottom:0.0,allow_row_split:false,..Default::default()};
assert_eq!(layout_table(&t,options),Err(TableLayoutError::NoPageArea));
}
 #[test]fn validates_numeric_options_before_layout(){let t=table(1,1);
let options=TableLayoutOptions{font_size:f32::NAN,..Default::default()};
assert_eq!(layout_table(&t,options),Err(TableLayoutError::InvalidOptions));
}
 #[test]fn merged_cells_keep_single_layout_anchor(){let mut t=table(2,2);
t.merge((0,0)..(1,2)).unwrap();
let result=layout_table(&t,Default::default()).unwrap();
assert_eq!(result.pages[0].rows[0].cells.len(),1);
assert!(result.pages[0].rows[0].cells[0].is_merged_anchor);
}
 #[test]fn explicit_newlines_increase_measured_lines(){let mut t=table(1,1);
t.set_text(0,0,"one\ntwo\nthree".into()).unwrap();
let result=layout_table(&t,Default::default()).unwrap();
assert_eq!(result.pages[0].rows[0].cells[0].line_count,3);
}
}
