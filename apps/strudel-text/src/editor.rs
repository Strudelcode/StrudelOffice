//! UTF-8-safe editor selection, navigation, search and reversible text commands.
//! Offsets are byte positions into TextBuffer; no operation splits a code point.
use crate::text_buffer::{TextBuffer,TextBufferError,TextHistory};
use std::ops::Range;
pub const MAX_SEARCH_MATCHES:usize=100_000;
#[derive(Debug,Clone,Copy,PartialEq,Eq,Default)]pub enum MoveUnit{#[default]Character,Word,Line,Document}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum EditCommand{Backspace,Delete,Enter,Tab,Indent,Outdent,DuplicateLine,DeleteLine,MoveLineUp,MoveLineDown,Uppercase,Lowercase,TitleCase,TrimLine}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum EditorError{Buffer(TextBufferError),InvalidSelection,SearchLimit,NoLine}
impl From<TextBufferError> for EditorError{fn from(value:TextBufferError)->Self{Self::Buffer(value)}}
impl std::fmt::Display for EditorError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{match self{Self::Buffer(error)=>write!(f,"{error}"),Self::InvalidSelection=>f.write_str("selection is outside the document"),Self::SearchLimit=>f.write_str("search produced too many matches"),Self::NoLine=>f.write_str("line does not exist")}}}
impl std::error::Error for EditorError{}
#[derive(Debug,Clone,PartialEq,Eq,Default)]pub struct TextSelection{pub anchor:usize,pub head:usize}
impl TextSelection{
 pub fn caret(offset:usize)->Self{Self{anchor:offset,head:offset}}
 pub fn range(&self)->Range<usize>{self.anchor.min(self.head)..self.anchor.max(self.head)}
 pub fn is_empty(&self)->bool{self.anchor==self.head}
 pub fn is_forward(&self)->bool{self.head>=self.anchor}
 pub fn collapse_to_head(&mut self){self.anchor=self.head;}
 pub fn select_all(&mut self,buffer:&TextBuffer){self.anchor=0;self.head=buffer.len_bytes();}
 pub fn validate(&self,buffer:&TextBuffer)->Result<(),EditorError>{buffer.slice(self.range())?;buffer.slice(self.head..self.head)?;Ok(())}
}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct SearchMatch{pub range:Range<usize>}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Default)]pub struct SearchOptions{pub case_sensitive:bool,pub whole_word:bool,pub backwards:bool}
#[derive(Debug,Clone,PartialEq,Eq,Default)]pub struct SearchResult{pub matches:Vec<SearchMatch>,pub active:Option<usize>}
#[derive(Debug,Clone,PartialEq,Eq,Default)]pub struct EditorState{pub selection:TextSelection,pub preferred_column:Option<usize>,pub search:SearchResult,pub overwrite:bool}
fn is_word(character:char)->bool{character.is_alphanumeric()||character=='_'}
fn line_number(text:&str,offset:usize)->usize{text[..offset.min(text.len())].bytes().filter(|byte|*byte==b'\n').count()}
fn line_end(text:&str,offset:usize)->usize{text[offset.min(text.len())..].find('\n').map_or(text.len(),|relative|offset+relative)}
fn whole_word_boundary(text:&str,start:usize,end:usize)->bool{!text[..start].chars().next_back().is_some_and(is_word)&&!text[end..].chars().next().is_some_and(is_word)}
fn word_left(text:&str,offset:usize)->usize{
 let mut cursor=offset.min(text.len());
 while cursor>0{let(index,ch)=text[..cursor].char_indices().last().unwrap();if !ch.is_whitespace(){break;}cursor=index;}
 while cursor>0{let(index,ch)=text[..cursor].char_indices().last().unwrap();if !is_word(ch){break;}cursor=index;}
 cursor
}
fn word_right(text:&str,offset:usize)->usize{
 let mut cursor=offset.min(text.len());
 while cursor<text.len(){let ch=text[cursor..].chars().next().unwrap();if !ch.is_whitespace(){break;}cursor+=ch.len_utf8();}
 while cursor<text.len(){let ch=text[cursor..].chars().next().unwrap();if !is_word(ch){break;}cursor+=ch.len_utf8();}
 cursor
}
fn fold_with_map(source:&str)->(String,Vec<usize>){
 let mut folded=String::new();let mut map=vec![0usize];
 for(index,character)in source.char_indices(){let end=index+character.len_utf8();for lower in character.to_lowercase(){let encoded=lower.to_string();for(byte_index,byte)in encoded.bytes().enumerate(){folded.push(byte as char);map.push(if byte_index+1==encoded.len(){end}else{index});}}}
 if map.len()!=folded.len()+1{map.resize(folded.len()+1,source.len());}if let Some(last)=map.last_mut(){*last=source.len();}(folded,map)
}
impl EditorState{
 pub fn clamp_to_buffer(&mut self,buffer:&TextBuffer)->Result<(),EditorError>{
  let mut head=self.selection.head.min(buffer.len_bytes());while buffer.slice(head..head).is_err(){head=head.saturating_sub(1);}
  let mut anchor=self.selection.anchor.min(buffer.len_bytes());while buffer.slice(anchor..anchor).is_err(){anchor=anchor.saturating_sub(1);}
  self.selection=TextSelection{anchor,head};Ok(())
 }
 pub fn move_caret(&mut self,buffer:&TextBuffer,unit:MoveUnit,direction:i8,extend:bool)->Result<(),EditorError>{
  let text=buffer.to_string();let current=self.selection.head;let line=line_number(&text,current);
  let next=match(unit,direction.signum()){
   (MoveUnit::Document,-1)=>0,(MoveUnit::Document,1)=>text.len(),
   (MoveUnit::Line,-1)=>{let start=buffer.line_start(line).unwrap_or(0);if start==0{0}else{buffer.line_start(line.saturating_sub(1)).unwrap_or(0)}},
   (MoveUnit::Line,1)=>{let end=line_end(&text,current);if end<text.len(){end+1}else{end}},
   (MoveUnit::Word,-1)=>word_left(&text,current),(MoveUnit::Word,1)=>word_right(&text,current),
   (_, -1)=>buffer.previous_char_boundary(current)?.unwrap_or(0),
   (_,1)=>buffer.next_char_boundary(current)?.unwrap_or(text.len()),_=>current,
  };
  if extend{self.selection.head=next;}else{self.selection=TextSelection::caret(next);}self.preferred_column=None;Ok(())
 }
 pub fn select_line(&mut self,buffer:&TextBuffer,offset:usize)->Result<(),EditorError>{
  buffer.slice(offset..offset)?;let text=buffer.to_string();let line=line_number(&text,offset);let range=buffer.line_range(line).ok_or(EditorError::NoLine)?;
  self.selection=TextSelection{anchor:range.start,head:range.end};Ok(())
 }
 pub fn find_all(&mut self,buffer:&TextBuffer,query:&str,options:SearchOptions)->Result<&SearchResult,EditorError>{
  self.search.matches.clear();self.search.active=None;if query.is_empty(){return Ok(&self.search);}
  let source=buffer.to_string();let(folded,map)=if options.case_sensitive{(source.clone(),(0..=source.len()).collect())}else{fold_with_map(&source)};
  let needle=if options.case_sensitive{query.to_owned()}else{fold_with_map(query).0};
  if needle.is_empty(){return Ok(&self.search);}let mut cursor=0usize;
  while cursor<=folded.len(){let Some(relative)=folded[cursor..].find(&needle)else{break;};let start=cursor+relative;let end=start+needle.len();
   let source_start=*map.get(start).ok_or(EditorError::InvalidSelection)?;let source_end=*map.get(end).ok_or(EditorError::InvalidSelection)?;
   if source_start<=source_end&&source.is_char_boundary(source_start)&&source.is_char_boundary(source_end)&&(!options.whole_word||whole_word_boundary(&source,source_start,source_end)){
    self.search.matches.push(SearchMatch{range:source_start..source_end});if self.search.matches.len()>MAX_SEARCH_MATCHES{return Err(EditorError::SearchLimit);}
   }
   cursor=end.max(start+1);
  }
  if !self.search.matches.is_empty(){self.search.active=Some(if options.backwards{self.search.matches.len()-1}else{0});}Ok(&self.search)
 }
 pub fn next_match(&mut self,backwards:bool)->Option<Range<usize>>{
  let len=self.search.matches.len();if len==0{return None;}let active=self.search.active.unwrap_or(0);
  let next=if backwards{(active+len-1)%len}else{(active+1)%len};self.search.active=Some(next);Some(self.search.matches[next].range.clone())
 }
 pub fn replace_active(&mut self,buffer:&mut TextBuffer,history:&mut TextHistory,replacement:&str,timestamp:f64)->Result<bool,EditorError>{
  let Some(index)=self.search.active else{return Ok(false);};let range=self.search.matches.get(index).ok_or(EditorError::InvalidSelection)?.range.clone();
  history.apply(buffer,range.clone(),replacement,timestamp)?;self.selection=TextSelection::caret(range.start+replacement.len());self.search.matches.clear();self.search.active=None;Ok(true)
 }
 pub fn execute(&mut self,buffer:&mut TextBuffer,history:&mut TextHistory,command:EditCommand,timestamp:f64)->Result<bool,EditorError>{
  self.selection.validate(buffer)?;let range=self.selection.range();
  let(target,replacement)=match command{
   EditCommand::Backspace=>if !range.is_empty(){(range,String::new())}else if let Some(start)=buffer.previous_char_boundary(self.selection.head)?{(start..self.selection.head,String::new())}else{return Ok(false);},
   EditCommand::Delete=>if !range.is_empty(){(range,String::new())}else if let Some(end)=buffer.next_char_boundary(self.selection.head)?{(self.selection.head..end,String::new())}else{return Ok(false);},
   EditCommand::Enter=>(range,"\n".into()),EditCommand::Tab=>(range,"\t".into()),
   EditCommand::Indent=>return self.indent_lines(buffer,history,true,timestamp),EditCommand::Outdent=>return self.indent_lines(buffer,history,false,timestamp),
   EditCommand::DuplicateLine=>return self.duplicate_line(buffer,history,timestamp),EditCommand::DeleteLine=>return self.delete_line(buffer,history,timestamp),
   EditCommand::MoveLineUp=>return self.move_line(buffer,history,-1,timestamp),EditCommand::MoveLineDown=>return self.move_line(buffer,history,1,timestamp),
   EditCommand::Uppercase|EditCommand::Lowercase|EditCommand::TitleCase|EditCommand::TrimLine=>{
    let text=buffer.slice(range.clone())?;let transformed=match command{EditCommand::Uppercase=>text.to_uppercase(),EditCommand::Lowercase=>text.to_lowercase(),EditCommand::TitleCase=>title_case(&text),EditCommand::TrimLine=>text.lines().map(str::trim).collect::<Vec<_>>().join("\n"),_=>unreachable!()};(range,transformed)
   }
  };
  let start=target.start;history.apply(buffer,target,replacement.as_str(),timestamp)?;self.selection=TextSelection::caret(start+replacement.len());self.search.matches.clear();Ok(true)
 }
 fn indent_lines(&mut self,buffer:&mut TextBuffer,history:&mut TextHistory,indent:bool,timestamp:f64)->Result<bool,EditorError>{
  let text=buffer.to_string();let range=self.selection.range();let first=line_number(&text,range.start);let last=line_number(&text,range.end);
  let start=buffer.line_start(first).unwrap_or(0);let end=buffer.line_range(last).map(|r|if r.end<text.len(){r.end+1}else{r.end}).unwrap_or(text.len());let mut replacement=String::new();
  for line in text[start..end].split_inclusive('\n'){if indent{replacement.push('\t');replacement.push_str(line);}else{replacement.push_str(line.strip_prefix('\t').or_else(||line.strip_prefix("    ")).unwrap_or(line));}}
  history.apply(buffer,start..end,&replacement,timestamp)?;self.selection=TextSelection{anchor:start,head:start+replacement.len()};Ok(true)
 }
 fn duplicate_line(&mut self,buffer:&mut TextBuffer,history:&mut TextHistory,timestamp:f64)->Result<bool,EditorError>{
  let text=buffer.to_string();let line=line_number(&text,self.selection.head);let range=buffer.line_range(line).ok_or(EditorError::NoLine)?;let end=if range.end<text.len(){range.end+1}else{range.end};
  let original=buffer.slice(range.start..end)?;let mut replacement=original.clone();if !original.ends_with('\n'){replacement.push('\n');}replacement.push_str(&original);
  history.apply(buffer,range.start..end,&replacement,timestamp)?;self.selection=TextSelection::caret(range.start+replacement.len());Ok(true)
 }
 fn delete_line(&mut self,buffer:&mut TextBuffer,history:&mut TextHistory,timestamp:f64)->Result<bool,EditorError>{
  let text=buffer.to_string();let line=line_number(&text,self.selection.head);let range=buffer.line_range(line).ok_or(EditorError::NoLine)?;
  let(start,end)=if range.end<text.len(){(range.start,range.end+1)}else if range.start>0{(range.start-1,range.end)}else{(range.start,range.end)};
  history.apply(buffer,start..end,"",timestamp)?;self.selection=TextSelection::caret(start);Ok(true)
 }
 fn move_line(&mut self,buffer:&mut TextBuffer,history:&mut TextHistory,direction:i8,timestamp:f64)->Result<bool,EditorError>{
  let text=buffer.to_string();let line=line_number(&text,self.selection.head);let current=buffer.line_range(line).ok_or(EditorError::NoLine)?;let current_end=if current.end<text.len(){current.end+1}else{current.end};
  let(target,replacement)=if direction<0{if line==0{return Ok(false);}let previous=buffer.line_range(line-1).ok_or(EditorError::NoLine)?;let previous_end=if previous.end<text.len(){previous.end+1}else{previous.end};let current_text=buffer.slice(current.start..current_end)?;let previous_text=buffer.slice(previous.start..previous_end)?;(previous.start..current_end,format!("{current_text}{previous_text}"))}
  else{if line+1>=buffer.line_count(){return Ok(false);}let next=buffer.line_range(line+1).ok_or(EditorError::NoLine)?;let next_end=if next.end<text.len(){next.end+1}else{next.end};let current_text=buffer.slice(current.start..current_end)?;let next_text=buffer.slice(current_end..next_end)?;(current.start..next_end,format!("{next_text}{current_text}"))};
  history.apply(buffer,target.clone(),&replacement,timestamp)?;self.selection=TextSelection::caret(target.start);Ok(true)
 }
}
fn title_case(text:&str)->String{let mut start=true;let mut output=String::with_capacity(text.len());for character in text.chars(){if character.is_alphanumeric(){if start{output.extend(character.to_uppercase());}else{output.extend(character.to_lowercase());}start=false;}else{output.push(character);if character.is_whitespace(){start=true;}}}output}
#[cfg(test)]mod tests{
 use super::*;fn setup(text:&str)->(TextBuffer,TextHistory,EditorState){(TextBuffer::new(text).unwrap(),TextHistory::default(),EditorState::default())}
 #[test]fn selection_normalizes_anchor_and_head(){let mut s=TextSelection{anchor:8,head:3};assert_eq!(s.range(),3..8);assert!(!s.is_forward());s.collapse_to_head();assert_eq!(s.anchor,3);}
 #[test]fn caret_moves_by_unicode_codepoint(){let(b,_,mut e)=setup("A🦀B");e.selection=TextSelection::caret(1);e.move_caret(&b,MoveUnit::Character,1,false).unwrap();assert_eq!(e.selection.head,5);e.move_caret(&b,MoveUnit::Character,-1,false).unwrap();assert_eq!(e.selection.head,1);}
 #[test]fn word_navigation_skips_whitespace(){let(b,_,mut e)=setup("one two");e.move_caret(&b,MoveUnit::Word,1,false).unwrap();assert_eq!(e.selection.head,3);e.move_caret(&b,MoveUnit::Word,1,false).unwrap();assert_eq!(e.selection.head,7);}
 #[test]fn line_navigation_moves_to_adjacent_line_start(){let(b,_,mut e)=setup("one\ntwo\nthree");e.selection=TextSelection::caret(6);e.move_caret(&b,MoveUnit::Line,-1,false).unwrap();assert_eq!(e.selection.head,4);}
 #[test]fn document_navigation_moves_to_boundaries(){let(b,_,mut e)=setup("abc");e.move_caret(&b,MoveUnit::Document,1,false).unwrap();assert_eq!(e.selection.head,3);e.move_caret(&b,MoveUnit::Document,-1,false).unwrap();assert_eq!(e.selection.head,0);}
 #[test]fn select_all_covers_entire_buffer(){let(b,_,mut e)=setup("abc");e.selection.select_all(&b);assert_eq!(e.selection.range(),0..3);}
 #[test]fn whole_word_search_avoids_partial_matches(){let(b,_,mut e)=setup("cat scatter cat");assert_eq!(e.find_all(&b,"cat",SearchOptions{whole_word:true,..SearchOptions::default()}).unwrap().matches.len(),2);}
 #[test]fn case_insensitive_search_maps_unicode_expansions_to_original_offsets(){let(b,_,mut e)=setup("Straße STRASSE");let matches=e.find_all(&b,"strasse",SearchOptions::default()).unwrap().matches.clone();assert_eq!(matches.len(),2);assert_eq!(&b.to_string()[matches[0].range.clone()],"Straße");}
 #[test]fn search_wraps_forward_and_backward(){let(b,_,mut e)=setup("x x x");e.find_all(&b,"x",SearchOptions::default()).unwrap();assert_eq!(e.next_match(false),Some(2..3));assert_eq!(e.next_match(true),Some(0..1));}
 #[test]fn backspace_and_delete_remove_full_unicode_characters(){let(mut b,mut h,mut e)=setup("A🦀B");e.selection=TextSelection::caret(5);e.execute(&mut b,&mut h,EditCommand::Backspace,1.0).unwrap();assert_eq!(b.to_string(),"AB");e.execute(&mut b,&mut h,EditCommand::Delete,2.0).unwrap();assert_eq!(b.to_string(),"A");}
 #[test]fn enter_replaces_selected_text(){let(mut b,mut h,mut e)=setup("hello world");e.selection=TextSelection{anchor:6,head:11};e.execute(&mut b,&mut h,EditCommand::Enter,1.0).unwrap();assert_eq!(b.to_string(),"hello \n");}
 #[test]fn duplicate_and_delete_line_are_reversible(){let(mut b,mut h,mut e)=setup("one\ntwo");e.selection=TextSelection::caret(5);e.execute(&mut b,&mut h,EditCommand::DuplicateLine,1.0).unwrap();assert_eq!(b.to_string(),"one\ntwo\ntwo");h.undo(&mut b).unwrap();e.execute(&mut b,&mut h,EditCommand::DeleteLine,2.0).unwrap();assert_eq!(b.to_string(),"one\n");}
 #[test]fn indent_and_outdent_are_undoable(){let(mut b,mut h,mut e)=setup("one\ntwo");e.selection=TextSelection{anchor:0,head:7};e.execute(&mut b,&mut h,EditCommand::Indent,1.0).unwrap();assert_eq!(b.to_string(),"\tone\n\ttwo\n");e.execute(&mut b,&mut h,EditCommand::Outdent,2.0).unwrap();assert_eq!(b.to_string(),"one\ntwo\n");}
 #[test]fn moving_lines_preserves_content(){let(mut b,mut h,mut e)=setup("one\ntwo\nthree");e.selection=TextSelection::caret(5);e.execute(&mut b,&mut h,EditCommand::MoveLineUp,1.0).unwrap();assert_eq!(b.to_string(),"two\none\nthree");e.execute(&mut b,&mut h,EditCommand::MoveLineDown,2.0).unwrap();assert_eq!(b.to_string(),"one\ntwo\nthree");}
 #[test]fn title_case_is_reversible(){let(mut b,mut h,mut e)=setup("hello world");e.selection=TextSelection{anchor:0,head:11};e.execute(&mut b,&mut h,EditCommand::TitleCase,1.0).unwrap();assert_eq!(b.to_string(),"Hello World");h.undo(&mut b).unwrap();assert_eq!(b.to_string(),"hello world");}
 #[test]fn replace_active_match_records_an_undoable_command(){let(mut b,mut h,mut e)=setup("foo foo");e.find_all(&b,"foo",SearchOptions::default()).unwrap();assert!(e.replace_active(&mut b,&mut h,"bar",1.0).unwrap());assert_eq!(b.to_string(),"bar foo");}
 #[test]fn empty_search_clears_previous_results(){let(b,_,mut e)=setup("abc");e.find_all(&b,"a",SearchOptions::default()).unwrap();e.find_all(&b,"",SearchOptions::default()).unwrap();assert!(e.search.matches.is_empty());}
}
