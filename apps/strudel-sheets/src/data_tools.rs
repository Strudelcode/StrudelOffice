//! Sparse worksheet data operations with atomic validation and bounded ranges.
use crate::workbook::{CellInput,CellValue,FormulaError,Worksheet};
use std::collections::HashSet;
pub const MAX_DATA_OPERATION_CELLS:usize=10_000;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum SearchMode{Values,Formulas,Both}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum FillDirection{Down,Right}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum FillMode{Copy,LinearSeries}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct CellAddress{pub row:u32,pub column:u32}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct DataError{pub message:String}
impl std::fmt::Display for DataError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(&self.message)}}
impl std::error::Error for DataError{}
fn parse_address(address:&str)->Result<CellAddress,FormulaError>{
 let split=address.bytes().position(|byte|byte.is_ascii_digit()).ok_or(FormulaError::InvalidReference)?;
 if split==0||split==address.len()||!address[..split].bytes().all(|byte|byte.is_ascii_alphabetic())||!address[split..].bytes().all(|byte|byte.is_ascii_digit()){return Err(FormulaError::InvalidReference);}
 let column=address[..split].bytes().try_fold(0u32,|value,byte|value.checked_mul(26)?.checked_add((byte.to_ascii_uppercase()-b'A'+1) as u32)).ok_or(FormulaError::InvalidReference)?;
 let row=address[split..].parse::<u32>().map_err(|_|FormulaError::InvalidReference)?;
 if row==0||row>1_000_000||column==0||column>16_384{return Err(FormulaError::InvalidReference);}Ok(CellAddress{row,column})
}
fn column_name(mut column:u32)->String{let mut result=String::new();while column>0{let r=((column-1)%26) as u8;result.insert(0,char::from(b'A'+r));column=(column-1)/26;}result}
fn address(row:u32,column:u32)->String{format!("{}{}",column_name(column),row)}
fn bounds(start:&str,end:&str)->Result<(u32,u32,u32,u32),FormulaError>{let a=parse_address(start)?;let b=parse_address(end)?;let(r1,r2)=(a.row.min(b.row),a.row.max(b.row));let(c1,c2)=(a.column.min(b.column),a.column.max(b.column));if (r2-r1+1).saturating_mul(c2-c1+1)>MAX_DATA_OPERATION_CELLS as u32{return Err(FormulaError::InvalidRange);}Ok((r1,r2,c1,c2))}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct SearchHit{pub address:String,pub input:CellInput,pub display:String}
pub fn find_cells(sheet:&Worksheet,query:&str,mode:SearchMode,case_sensitive:bool)->Result<Vec<SearchHit>,FormulaError>{
 if query.is_empty()||query.len()>4096{return Ok(Vec::new());}
 let needle=if case_sensitive{query.to_owned()}else{query.to_lowercase()};let mut hits=Vec::new();
 for(coordinate,cell)in sheet.cells(){
  let formula=match &cell.input{CellInput::Formula(value)=>Some(value.as_str()),_=>None};
  let display=match &cell.input{CellInput::Blank=>String::new(),CellInput::Number(value)=>value.to_string(),CellInput::Text(value)=>value.clone(),CellInput::Formula(_)=>match sheet.value(&address(coordinate.row,coordinate.column))?{CellValue::Number(value)=>value.to_string(),CellValue::Text(value)=>value}};
  let value_match=if mode!=SearchMode::Formulas{let haystack=if case_sensitive{display.clone()}else{display.to_lowercase()};haystack.contains(&needle)}else{false};
  let formula_match=if mode!=SearchMode::Values{formula.is_some_and(|formula|{let haystack=if case_sensitive{formula.to_owned()}else{formula.to_lowercase()};haystack.contains(&needle)})}else{false};
  if value_match||formula_match{hits.push(SearchHit{address:address(coordinate.row,coordinate.column),input:cell.input.clone(),display});}
  if hits.len()>=MAX_DATA_OPERATION_CELLS{break;}
 }
 Ok(hits)
}
pub fn replace_text(sheet:&mut Worksheet,query:&str,replacement:&str,case_sensitive:bool)->Result<usize,FormulaError>{
 if query.is_empty()||query.len()>4096||replacement.len()>4096{return Err(FormulaError::InvalidFormula);}
 let mut changes=Vec::new();
 for(coordinate,cell)in sheet.cells(){
  if let CellInput::Text(value)=&cell.input{
   let haystack=if case_sensitive{value.clone()}else{value.to_lowercase()};
   let needle=if case_sensitive{query.to_owned()}else{query.to_lowercase()};
   if haystack.contains(&needle){let replaced=if case_sensitive{value.replace(query,replacement)}else{replace_case_insensitive(value,query,replacement)};changes.push((address(coordinate.row,coordinate.column),CellInput::Text(replaced)));}
  }
 }
 if changes.len()>MAX_DATA_OPERATION_CELLS{return Err(FormulaError::ResourceLimit);}
 sheet.set_many(changes).map_err(|_|FormulaError::ResourceLimit)
}
fn replace_case_insensitive(source:&str,query:&str,replacement:&str)->String{
 let (folded,map)=fold_with_offsets(source);
 let needle=query.to_lowercase();
 if needle.is_empty(){return source.to_owned();}
 let mut output=String::new();
 let mut source_cursor=0usize;
 let mut folded_cursor=0usize;
 while folded_cursor<=folded.len(){
  let Some(relative)=folded[folded_cursor..].find(&needle)else{break;};
  let start=folded_cursor+relative;
  let end=start+needle.len();
  let source_start=map[start];
  let source_end=map[end];
  if source_start<source_cursor||source_start==source_end||!source.is_char_boundary(source_start)||!source.is_char_boundary(source_end){
   folded_cursor=end.max(start+1);
   continue;
  }
  output.push_str(&source[source_cursor..source_start]);
  output.push_str(replacement);
  source_cursor=source_end;
  folded_cursor=end;
 }
 output.push_str(&source[source_cursor..]);
 output
}
fn fold_with_offsets(source:&str)->(String,Vec<usize>){
 let mut folded=String::new();
 let mut offsets=vec![0usize];
 for (start,character) in source.char_indices(){
  let end=start+character.len_utf8();
  for lower in character.to_lowercase(){
   let encoded=lower.to_string();
   folded.push_str(&encoded);
   for (index,_) in encoded.bytes().enumerate(){
    offsets.push(if index+1==encoded.len(){end}else{start});
   }
  }
 }
 if let Some(last)=offsets.last_mut(){*last=source.len();}
 (folded,offsets)
}
pub fn transpose(sheet:&mut Worksheet,start:&str,end:&str)->Result<usize,FormulaError>{
 let(r1,r2,c1,c2)=bounds(start,end)?;let rows=(r2-r1+1) as usize;let columns=(c2-c1+1) as usize;
 let mut final_values=std::collections::BTreeMap::new();
 for row in r1..=r2{for column in c1..=c2{final_values.insert(address(row,column),CellInput::Blank);}}
 for row in 0..rows{for column in 0..columns{
  let source=address(r1+row as u32,c1+column as u32);
  let destination=address(r1+column as u32,c1+row as u32);
  final_values.insert(destination,sheet.input(&source)?);
 }}
 sheet.set_many(final_values.into_iter().collect()).map_err(|_|FormulaError::ResourceLimit)
}
pub fn remove_duplicate_rows(sheet:&mut Worksheet,start:&str,end:&str)->Result<usize,FormulaError>{
 let(r1,r2,c1,c2)=bounds(start,end)?;let mut seen=HashSet::new();let mut duplicate_rows=Vec::new();
 for row in r1..=r2{let mut key=Vec::new();for column in c1..=c2{let value=sheet.input(&address(row,column))?;key.push(match value{CellInput::Blank=>"B".to_owned(),CellInput::Number(number)=>format!("N:{:016x}",number.to_bits()),CellInput::Text(text)=>format!("T:{}:{text}",text.len()),CellInput::Formula(formula)=>format!("F:{}:{formula}",formula.len())});}if !seen.insert(key){duplicate_rows.push(row);}}
 let mut changes=Vec::new();for row in duplicate_rows.iter().rev(){for column in c1..=c2{changes.push((address(*row,column),CellInput::Blank));}}
 if changes.len()>MAX_DATA_OPERATION_CELLS{return Err(FormulaError::ResourceLimit);}sheet.set_many(changes).map_err(|_|FormulaError::ResourceLimit)?;Ok(duplicate_rows.len())
}
pub fn fill_range(sheet:&mut Worksheet,start:&str,end:&str,direction:FillDirection,mode:FillMode)->Result<usize,FormulaError>{
 let(r1,r2,c1,c2)=bounds(start,end)?;let mut changes=Vec::new();
 match direction{
  FillDirection::Down=>for column in c1..=c2{let seed=sheet.input(&address(r1,column))?;let second=if r1<r2{sheet.input(&address(r1+1,column))?}else{CellInput::Blank};let step=match(&seed,&second){(CellInput::Number(a),CellInput::Number(b))=>b-a,_=>1.0};for row in r1+1..=r2{let value=if mode==FillMode::Copy{seed.clone()}else{match &seed{CellInput::Number(start)=>CellInput::Number(*start+step*(row-r1) as f64),_=>seed.clone()}};changes.push((address(row,column),value));}},
  FillDirection::Right=>for row in r1..=r2{let seed=sheet.input(&address(row,c1))?;let second=if c1<c2{sheet.input(&address(row,c1+1))?}else{CellInput::Blank};let step=match(&seed,&second){(CellInput::Number(a),CellInput::Number(b))=>b-a,_=>1.0};for column in c1+1..=c2{let value=if mode==FillMode::Copy{seed.clone()}else{match &seed{CellInput::Number(start)=>CellInput::Number(*start+step*(column-c1) as f64),_=>seed.clone()}};changes.push((address(row,column),value));}},
 }
 sheet.set_many(changes).map_err(|_|FormulaError::ResourceLimit)
}
pub fn split_text_to_columns(sheet:&mut Worksheet,column:u32,first_row:u32,last_row:u32,delimiter:&str,destination_column:u32)->Result<usize,FormulaError>{
 if delimiter.is_empty()||delimiter.len()>64||first_row==0||last_row<first_row||last_row-first_row>MAX_DATA_OPERATION_CELLS as u32||destination_column==0||destination_column>16_384{return Err(FormulaError::InvalidRange);}
 let mut changes=Vec::new();for row in first_row..=last_row{let source=sheet.input(&address(row,column))?;if let CellInput::Text(value)=source{for(offset,part)in value.split(delimiter).enumerate(){let target=destination_column.checked_add(offset as u32).filter(|column|*column<=16_384).ok_or(FormulaError::InvalidRange)?;changes.push((address(row,target),CellInput::Text(part.to_owned())));}}}
 if changes.len()>MAX_DATA_OPERATION_CELLS{return Err(FormulaError::ResourceLimit);}sheet.set_many(changes).map_err(|_|FormulaError::ResourceLimit)
}
#[cfg(test)]mod tests{
 use super::*;
 fn sheet()->Worksheet{let mut s=Worksheet::new("Data");for(row,name,value)in[(1,"Name",0.0),(2,"Alpha",10.0),(3,"Beta",20.0),(4,"Alpha",10.0)]{s.set(&format!("A{row}"),CellInput::Text(name.into())).unwrap();s.set(&format!("B{row}"),CellInput::Number(value)).unwrap();}s}
 #[test]fn find_searches_values_and_formula_text(){let mut s=sheet();s.set("C1",CellInput::Formula("=B2*2".into())).unwrap();assert_eq!(find_cells(&s,"alpha",SearchMode::Values,false).unwrap().len(),2);assert_eq!(find_cells(&s,"B2",SearchMode::Formulas,true).unwrap().len(),1);}
 #[test]fn replace_text_is_case_insensitive_and_batched(){let mut s=sheet();assert_eq!(replace_text(&mut s,"alpha","Gamma",false).unwrap(),2);assert_eq!(s.input("A2").unwrap(),CellInput::Text("Gamma".into()));}
 #[test]fn transpose_swaps_a_bounded_matrix(){let mut s=sheet();transpose(&mut s,"A1","B2").unwrap();assert_eq!(s.input("A1").unwrap(),CellInput::Text("Name".into()));assert_eq!(s.input("A2").unwrap(),CellInput::Number(0.0));assert_eq!(s.input("B1").unwrap(),CellInput::Text("Alpha".into()));}
 #[test]fn duplicate_row_removal_keeps_first_occurrence(){let mut s=sheet();assert_eq!(remove_duplicate_rows(&mut s,"A2","B4").unwrap(),1);assert_eq!(s.input("A4").unwrap(),CellInput::Blank);}
 #[test]fn fill_copy_repeats_seed_values(){let mut s=sheet();fill_range(&mut s,"B2","B4",FillDirection::Down,FillMode::Copy).unwrap();assert_eq!(s.input("B4").unwrap(),CellInput::Number(10.0));}
 #[test]fn fill_linear_series_uses_the_first_two_values_as_step(){let mut s=sheet();fill_range(&mut s,"B2","B4",FillDirection::Down,FillMode::LinearSeries).unwrap();assert_eq!(s.input("B4").unwrap(),CellInput::Number(30.0));}
 #[test]fn split_text_to_columns_handles_multiple_fields(){let mut s=Worksheet::new("Split");s.set("A1",CellInput::Text("one|two|three".into())).unwrap();assert_eq!(split_text_to_columns(&mut s,1,1,1,"|",2).unwrap(),3);assert_eq!(s.input("D1").unwrap(),CellInput::Text("three".into()));}
 #[test]fn rejects_empty_delimiters_and_invalid_ranges(){let mut s=sheet();assert_eq!(split_text_to_columns(&mut s,1,1,2,"",2),Err(FormulaError::InvalidRange));assert_eq!(transpose(&mut s,"A1","XFD1000"),Err(FormulaError::InvalidRange));}
}
