//! Bounded editable document tables with structural operations and TSV interchange.
use std::ops::Range;

pub const MAX_TABLE_ROWS:usize=5_000;

pub const MAX_TABLE_COLUMNS:usize=256;

pub const MAX_TABLE_CELLS:usize=100_000;

pub const MAX_TABLE_TEXT_BYTES:usize=8*1024*1024;

#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum CellAlignment{Start,Center,End}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum CellVerticalAlignment{Top,Center,Bottom}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum TableBorder{None,Thin,Medium,Thick}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct CellStyle{pub horizontal:CellAlignment,pub vertical:CellVerticalAlignment,pub bold:bool,pub italic:bool,pub background:u32,pub border:TableBorder}
impl Default for CellStyle{fn default()->Self{Self{horizontal:CellAlignment::Start,vertical:CellVerticalAlignment::Center,bold:false,italic:false,background:0xFFFF_FFFF,border:TableBorder::Thin}}}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct TableCell{pub text:String,pub style:CellStyle,pub row_span:u16,pub column_span:u16,pub covered_by:Option<(usize,usize)>}
impl Default for TableCell{fn default()->Self{Self{text:String::new(),style:CellStyle::default(),row_span:1,column_span:1,covered_by:None}}}
#[derive(Debug,Clone,PartialEq)]pub struct DocumentTable{pub id:u64,pub anchor:usize,pub rows:Vec<Vec<TableCell>>,pub column_widths:Vec<f32>,pub row_heights:Vec<f32>,pub header_rows:usize,pub repeat_header:bool,pub border:TableBorder}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum TableError{InvalidDimensions,InvalidRange,InvalidCell,CellCovered,MergeConflict,NotMerged,ResourceLimit,InvalidWidth,InvalidTsv}
impl std::fmt::Display for TableError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidDimensions=>"table dimensions are invalid",Self::InvalidRange=>"table range is invalid",Self::InvalidCell=>"table cell is invalid",Self::CellCovered=>"table cell belongs to a merged cell",Self::MergeConflict=>"merge range overlaps an existing merge",Self::NotMerged=>"selected cell is not a merged cell",Self::ResourceLimit=>"table resource limit exceeded",Self::InvalidWidth=>"column width is invalid",Self::InvalidTsv=>"TSV input is malformed"})}}
impl std::error::Error for TableError{}
impl DocumentTable{
 pub fn new(id:u64,anchor:usize,rows:usize,columns:usize)->Result<Self,TableError>{
  if rows==0||columns==0||rows>MAX_TABLE_ROWS||columns>MAX_TABLE_COLUMNS||rows.saturating_mul(columns)>MAX_TABLE_CELLS{return Err(TableError::InvalidDimensions);
}
  Ok(Self{id,anchor,rows:vec![vec![TableCell::default();
columns];
rows],column_widths:vec![96.0;
columns],row_heights:vec![24.0;
rows],header_rows:0,repeat_header:false,border:TableBorder::Thin})
 }
 pub fn row_count(&self)->usize{self.rows.len()}pub fn column_count(&self)->usize{self.rows.first().map(Vec::len).unwrap_or(0)}
 pub fn cell(&self,row:usize,column:usize)->Result<&TableCell,TableError>{self.rows.get(row).and_then(|r|r.get(column)).ok_or(TableError::InvalidCell)}
 pub fn cell_mut(&mut self,row:usize,column:usize)->Result<&mut TableCell,TableError>{self.rows.get_mut(row).and_then(|r|r.get_mut(column)).ok_or(TableError::InvalidCell)}
 pub fn set_text(&mut self,row:usize,column:usize,text:String)->Result<(),TableError>{
  if text.len()>MAX_TABLE_TEXT_BYTES||self.total_text_bytes().saturating_sub(self.cell(row,column)?.text.len()).saturating_add(text.len())>MAX_TABLE_TEXT_BYTES{return Err(TableError::ResourceLimit);
}
  let cell=self.cell_mut(row,column)?;
if cell.covered_by.is_some(){return Err(TableError::CellCovered);
}cell.text=text;
Ok(())
 }
 pub fn set_column_width(&mut self,column:usize,width:f32)->Result<(),TableError>{if !width.is_finite()||!(12.0..=2_000.0).contains(&width){return Err(TableError::InvalidWidth);
}*self.column_widths.get_mut(column).ok_or(TableError::InvalidCell)?=width;
Ok(())}
 pub fn set_header_rows(&mut self,count:usize)->Result<(),TableError>{if count>self.row_count(){return Err(TableError::InvalidRange);
}self.header_rows=count;
Ok(())}
 pub fn total_text_bytes(&self)->usize{self.rows.iter().flatten().map(|c|c.text.len()).sum()}
 pub fn merge(&mut self,range:Range<(usize,usize)>)->Result<(),TableError>{
  let((top,left),(bottom,right))=(range.start,range.end);

  if top>=bottom||left>=right||bottom>self.row_count()||right>self.column_count(){return Err(TableError::InvalidRange);
}
  for row in top..bottom{for col in left..right{let c=&self.rows[row][col];
if c.covered_by.is_some()||c.row_span>1||c.column_span>1{return Err(TableError::MergeConflict);
}}}
  let mut joined=String::new();
for row in top..bottom{for col in left..right{let text=&self.rows[row][col].text;
if !text.is_empty(){if !joined.is_empty(){joined.push('\n');
}joined.push_str(text);
}}}
  let mut selected_bytes=0usize;
for row in top..bottom{for col in left..right{selected_bytes=selected_bytes.saturating_add(self.rows[row][col].text.len());
}}if self.total_text_bytes().saturating_sub(selected_bytes).saturating_add(joined.len())>MAX_TABLE_TEXT_BYTES{return Err(TableError::ResourceLimit);
}
  self.rows[top][left].text=joined;
self.rows[top][left].row_span=(bottom-top)as u16;
self.rows[top][left].column_span=(right-left)as u16;

  for row in top..bottom{for col in left..right{if row==top&&col==left{continue;
}self.rows[row][col].text.clear();
self.rows[row][col].covered_by=Some((top,left));
}}
  Ok(())
 }
 pub fn split(&mut self,row:usize,column:usize)->Result<(),TableError>{
  let cell=self.cell(row,column)?;
if cell.covered_by.is_some(){return Err(TableError::CellCovered);
}if cell.row_span==1&&cell.column_span==1{return Err(TableError::NotMerged);
}
  let bottom=row+cell.row_span as usize;
let right=column+cell.column_span as usize;

  if bottom>self.row_count()||right>self.column_count(){return Err(TableError::InvalidDimensions);
}
  self.rows[row][column].row_span=1;
self.rows[row][column].column_span=1;

  for r in row..bottom{for c in column..right{if r==row&&c==column{continue;
}let target=&mut self.rows[r][c];
target.covered_by=None;
target.row_span=1;
target.column_span=1;
}}
  Ok(())
 }
 pub fn insert_row(&mut self,index:usize)->Result<(),TableError>{
  if index>self.row_count()||self.row_count()>=MAX_TABLE_ROWS||self.row_count().saturating_add(1).saturating_mul(self.column_count())>MAX_TABLE_CELLS{return Err(TableError::InvalidDimensions);
}
  if self.rows.iter().enumerate().any(|(r,row)|row.iter().enumerate().any(|(c,cell)|cell.row_span>1&&r<index&&r+cell.row_span as usize>index)){return Err(TableError::MergeConflict);
}
  let columns=self.column_count();
self.rows.insert(index,vec![TableCell::default();
columns]);
self.row_heights.insert(index,24.0);
for row in &mut self.rows{for cell in row{if let Some((r,c))=cell.covered_by{if r>=index{cell.covered_by=Some((r+1,c));
}}}}if index<self.header_rows{self.header_rows+=1;
}Ok(())
 }
 pub fn remove_row(&mut self,index:usize)->Result<(),TableError>{
  if self.row_count()<=1||index>=self.row_count(){return Err(TableError::InvalidRange);
}
  if self.rows[index].iter().any(|cell|cell.covered_by.is_some()||cell.row_span>1){return Err(TableError::MergeConflict);
}
  self.rows.remove(index);
self.row_heights.remove(index);
if index<self.header_rows{self.header_rows-=1;
}self.header_rows=self.header_rows.min(self.row_count());
self.rebase_covered_rows(index);
Ok(())
 }
 fn rebase_covered_rows(&mut self,removed:usize){for row in &mut self.rows{for cell in row{if let Some((r,c))=cell.covered_by{if r>removed{cell.covered_by=Some((r-1,c));
}}}}}
 pub fn insert_column(&mut self,index:usize)->Result<(),TableError>{
  if index>self.column_count()||self.column_count()>=MAX_TABLE_COLUMNS||self.row_count().saturating_mul(self.column_count()+1)>MAX_TABLE_CELLS{return Err(TableError::InvalidDimensions);
}
  if self.rows.iter().enumerate().any(|(r,row)|row.iter().enumerate().any(|(c,cell)|cell.column_span>1&&c<index&&c+cell.column_span as usize>index)){return Err(TableError::MergeConflict);
}
  for row in &mut self.rows{row.insert(index,TableCell::default());
}for row in &mut self.rows{for cell in row{if let Some((r,c))=cell.covered_by{if c>=index{cell.covered_by=Some((r,c+1));
}}}}self.column_widths.insert(index,96.0);
Ok(())
 }
 pub fn remove_column(&mut self,index:usize)->Result<(),TableError>{
  if self.column_count()<=1||index>=self.column_count(){return Err(TableError::InvalidRange);
}
  if self.rows.iter().any(|row|row[index].covered_by.is_some()||row[index].column_span>1){return Err(TableError::MergeConflict);
}
  for row in &mut self.rows{row.remove(index);
for cell in row{if let Some((r,c))=cell.covered_by{if c>index{cell.covered_by=Some((r,c-1));
}}}}self.column_widths.remove(index);
Ok(())
 }
 pub fn validate(&self)->Result<(),TableError>{
  let rows=self.row_count();
let columns=self.column_count();
if rows==0||columns==0||rows>MAX_TABLE_ROWS||columns>MAX_TABLE_COLUMNS||rows.saturating_mul(columns)>MAX_TABLE_CELLS||self.row_heights.len()!=rows||self.column_widths.len()!=columns||self.header_rows>rows{return Err(TableError::InvalidDimensions);
}
  if self.row_heights.iter().any(|h|!h.is_finite()||*h<8.0||*h>2_000.0)||self.column_widths.iter().any(|w|!w.is_finite()||*w<12.0||*w>2_000.0){return Err(TableError::InvalidWidth);
}
  for(r,row)in self.rows.iter().enumerate(){if row.len()!=columns{return Err(TableError::InvalidDimensions);
}for(c,cell)in row.iter().enumerate(){if cell.text.len()>MAX_TABLE_TEXT_BYTES{return Err(TableError::ResourceLimit);
}if let Some((anchor_r,anchor_c))=cell.covered_by{let anchor=self.rows.get(anchor_r).and_then(|v|v.get(anchor_c)).ok_or(TableError::InvalidCell)?;
if anchor.covered_by.is_some()||r<anchor_r||c<anchor_c||r>=anchor_r+anchor.row_span as usize||c>=anchor_c+anchor.column_span as usize{return Err(TableError::InvalidCell);
}}else{if cell.row_span==0||cell.column_span==0||r+cell.row_span as usize>rows||c+cell.column_span as usize>columns{return Err(TableError::InvalidCell);
}if cell.row_span>1||cell.column_span>1{for rr in r..r+cell.row_span as usize{for cc in c..c+cell.column_span as usize{if rr==r&&cc==c{continue;
}if self.rows[rr][cc].covered_by!=Some((r,c)){return Err(TableError::InvalidCell);
}}}}}}}
  if self.total_text_bytes()>MAX_TABLE_TEXT_BYTES{Err(TableError::ResourceLimit)}else{Ok(())}
 }
 pub fn to_tsv(&self)->String{let mut out=String::new();
for(r,row)in self.rows.iter().enumerate(){if r>0{out.push('\n');
}for(c,cell)in row.iter().enumerate(){if c>0{out.push('\t');
}if cell.covered_by.is_none(){out.push_str(&cell.text.replace('\t'," ").replace('\n'," "));
}}}out}
 pub fn from_tsv(id:u64,anchor:usize,input:&str)->Result<Self,TableError>{
  if input.len()>MAX_TABLE_TEXT_BYTES{return Err(TableError::ResourceLimit);
}let rows=parse_tsv(input)?;
let columns=rows.iter().map(Vec::len).max().unwrap_or(0);
if rows.is_empty()||columns==0{return Err(TableError::InvalidDimensions);
}
  let mut table=Self::new(id,anchor,rows.len(),columns)?;
for(r,row)in rows.iter().enumerate(){for(c,text)in row.iter().enumerate(){table.set_text(r,c,text.clone())?;
}}Ok(table)
 }
}
fn parse_tsv(input:&str)->Result<Vec<Vec<String>>,TableError>{
 let mut rows=Vec::new();
let mut row=Vec::new();
let mut cell=String::new();
let mut chars=input.chars().peekable();
let mut quoted=false;
let mut after_quote=false;

 while let Some(ch)=chars.next(){if quoted{if ch=='"'{if chars.peek()==Some(&'"'){chars.next();
cell.push('"');
}else{quoted=false;
after_quote=true;
}}else{cell.push(ch);
}}else if after_quote{match ch{'\t'=>{row.push(std::mem::take(&mut cell));
after_quote=false;
},'\n'=>{row.push(std::mem::take(&mut cell));
rows.push(std::mem::take(&mut row));
after_quote=false;
},'\r'=>{},_=>return Err(TableError::InvalidTsv)}}else{match ch{'"' if cell.is_empty()=>quoted=true,'\t'=>row.push(std::mem::take(&mut cell)),'\n'=>{row.push(std::mem::take(&mut cell));
rows.push(std::mem::take(&mut row));
},'\r'=>{},_=>cell.push(ch)}}if cell.len()>MAX_TABLE_TEXT_BYTES{return Err(TableError::ResourceLimit);
}}
 if quoted{return Err(TableError::InvalidTsv);
}row.push(cell);
if !row.is_empty(){rows.push(row);
}if rows.len()>MAX_TABLE_ROWS||rows.iter().any(|r|r.len()>MAX_TABLE_COLUMNS){return Err(TableError::ResourceLimit);
}Ok(rows)
}
#[cfg(test)]mod tests{
 use super::*;

 #[test]fn creates_and_edits_bounded_tables(){let mut t=DocumentTable::new(1,0,3,2).unwrap();
t.set_text(1,1,"value".into()).unwrap();
assert_eq!(t.cell(1,1).unwrap().text,"value");
assert!(t.set_column_width(0,120.0).is_ok());
t.validate().unwrap();
}
 #[test]fn inserts_and_removes_rows_and_columns(){let mut t=DocumentTable::new(1,0,2,2).unwrap();
t.insert_row(1).unwrap();
t.insert_column(1).unwrap();
assert_eq!((t.row_count(),t.column_count()),(3,3));
t.remove_row(0).unwrap();
t.remove_column(0).unwrap();
t.validate().unwrap();
}
 #[test]fn merge_preserves_text_and_split_restores_cells(){let mut t=DocumentTable::new(1,0,2,2).unwrap();
t.set_text(0,0,"A".into()).unwrap();
t.set_text(0,1,"B".into()).unwrap();
t.merge((0,0)..(1,2)).unwrap();
assert_eq!(t.cell(0,0).unwrap().text,"A\nB");
assert_eq!(t.set_text(0,1,"x".into()),Err(TableError::CellCovered));
t.split(0,0).unwrap();
assert_eq!(t.cell(0,1).unwrap().covered_by,None);
t.validate().unwrap();
}
 #[test]fn rejects_overlapping_merges_and_invalid_ranges(){let mut t=DocumentTable::new(1,0,3,3).unwrap();
t.merge((0,0)..(2,2)).unwrap();
assert_eq!(t.merge((1,1)..(3,3)),Err(TableError::MergeConflict));
}
 #[test]fn tsv_roundtrip_preserves_quotes_tabs_and_newlines(){let input="Name\tNote\nAda\t\"uses \"\"logic\"\"\"";
let t=DocumentTable::from_tsv(1,0,input).unwrap();
assert_eq!(t.cell(1,1).unwrap().text,"uses \"logic\"");
assert_eq!(DocumentTable::from_tsv(2,0,&t.to_tsv()).unwrap().cell(1,1).unwrap().text,"uses \"logic\"");
}
 #[test]fn malformed_tsv_and_oversized_dimensions_are_rejected(){assert_eq!(DocumentTable::from_tsv(1,0,"\"unterminated"),Err(TableError::InvalidTsv));
assert_eq!(DocumentTable::new(1,0,MAX_TABLE_ROWS,MAX_TABLE_COLUMNS),Err(TableError::InvalidDimensions));
}
}

#[cfg(test)]mod merged_table_rebase_tests{
 use super::*;

 #[test]fn inserting_before_merged_cells_rebases_the_anchor(){let mut t=DocumentTable::new(1,0,3,3).unwrap();
t.merge((1,1)..(3,3)).unwrap();
t.insert_row(0).unwrap();
t.insert_column(0).unwrap();
assert_eq!(t.cell(2,2).unwrap().row_span,2);
assert_eq!(t.cell(3,3).unwrap().covered_by,Some((2,2)));
t.validate().unwrap();
}
 #[test]fn removing_header_rows_updates_header_count(){let mut t=DocumentTable::new(1,0,3,2).unwrap();
t.set_header_rows(2).unwrap();
t.remove_row(0).unwrap();
assert_eq!(t.header_rows,1);
t.validate().unwrap();
}
}
