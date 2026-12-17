//! Bounded footnote/endnote storage with stable IDs and transactional anchor rebasing.
use std::ops::Range;

pub const MAX_NOTES:usize=10_000;

pub const MAX_NOTE_BYTES:usize=64*1024;

pub const MAX_TOTAL_NOTE_BYTES:usize=8*1024*1024;

#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum NoteKind{Footnote,Endnote}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum NoteNumberFormat{Decimal,DecimalLeadingZero,LowerRoman,UpperRoman,LowerAlpha,UpperAlpha}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum DeletedAnchorPolicy{Remove,CollapseToEditStart,Reject}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct NoteAnchor{pub start:usize,pub end:usize}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct Note{pub id:u64,pub kind:NoteKind,pub anchor:NoteAnchor,pub text:String}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum NoteError{InvalidAnchor,InvalidText,TooManyNotes,ResourceLimit,MissingNote,OverlappingEdit,IdExhausted}
impl std::fmt::Display for NoteError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidAnchor=>"note anchor is outside the document",Self::InvalidText=>"note text is empty or too large",Self::TooManyNotes=>"note count limit exceeded",Self::ResourceLimit=>"note storage budget exceeded",Self::MissingNote=>"note does not exist",Self::OverlappingEdit=>"edit intersects a note anchor",Self::IdExhausted=>"note identifier space exhausted"})}}
impl std::error::Error for NoteError{}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct NumberedNote{pub id:u64,pub kind:NoteKind,pub number:u32,pub marker:String,pub anchor:NoteAnchor,pub text:String}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct NoteStore{notes:Vec<Note>,next_id:u64,format:NoteNumberFormat,restart_each_section:bool}
impl Default for NoteStore{fn default()->Self{Self{notes:Vec::new(),next_id:1,format:NoteNumberFormat::Decimal,restart_each_section:false}}}
impl NoteStore{
 pub fn notes(&self)->&[Note]{&self.notes}
 pub fn set_numbering(&mut self,format:NoteNumberFormat,restart_each_section:bool){self.format=format;
self.restart_each_section=restart_each_section;
}
 pub fn add(&mut self,kind:NoteKind,anchor:Range<usize>,text:String,document_len:usize)->Result<u64,NoteError>{
  if anchor.start>anchor.end||anchor.end>document_len{return Err(NoteError::InvalidAnchor);
}
  if text.trim().is_empty()||text.len()>MAX_NOTE_BYTES{return Err(NoteError::InvalidText);
}
  if self.notes.len()>=MAX_NOTES{return Err(NoteError::TooManyNotes);
}
  let total=self.notes.iter().map(|n|n.text.len()).sum::<usize>().saturating_add(text.len());
if total>MAX_TOTAL_NOTE_BYTES{return Err(NoteError::ResourceLimit);
}
  let id=self.next_id;
self.next_id=self.next_id.checked_add(1).ok_or(NoteError::IdExhausted)?;

  self.notes.push(Note{id,kind,anchor:NoteAnchor{start:anchor.start,end:anchor.end},text});
Ok(id)
 }
 pub fn update_text(&mut self,id:u64,text:String)->Result<(),NoteError>{
  if text.trim().is_empty()||text.len()>MAX_NOTE_BYTES{return Err(NoteError::InvalidText);
}
  let note=self.notes.iter().find(|n|n.id==id).ok_or(NoteError::MissingNote)?;

  let total=self.notes.iter().map(|n|n.text.len()).sum::<usize>().saturating_sub(note.text.len()).saturating_add(text.len());

  if total>MAX_TOTAL_NOTE_BYTES{return Err(NoteError::ResourceLimit);
}
  self.notes.iter_mut().find(|n|n.id==id).ok_or(NoteError::MissingNote)?.text=text;
Ok(())
 }
 pub fn remove(&mut self,id:u64)->Result<Note,NoteError>{let index=self.notes.iter().position(|n|n.id==id).ok_or(NoteError::MissingNote)?;
Ok(self.notes.remove(index))}
 pub fn move_anchor(&mut self,id:u64,anchor:Range<usize>,document_len:usize)->Result<(),NoteError>{
  if anchor.start>anchor.end||anchor.end>document_len{return Err(NoteError::InvalidAnchor);
}
  self.notes.iter_mut().find(|n|n.id==id).ok_or(NoteError::MissingNote)?.anchor=NoteAnchor{start:anchor.start,end:anchor.end};
Ok(())
 }
 /// Applies a document byte edit to every note anchor atomically.
 pub fn apply_edit(&mut self,edit:Range<usize>,inserted_bytes:usize,policy:DeletedAnchorPolicy)->Result<(),NoteError>{
  if edit.start>edit.end{return Err(NoteError::InvalidAnchor);
}
  let removed=edit.end-edit.start;
let delta=inserted_bytes as i128-removed as i128;
let mut staged=self.notes.clone();
let mut remove_ids=Vec::new();

  for note in &mut staged{
   let a=&mut note.anchor;

   if a.end<=edit.start{continue;
}
   if a.start>=edit.end{a.start=shift(a.start,delta)?;
a.end=shift(a.end,delta)?;
continue;
}
   match policy{DeletedAnchorPolicy::Remove=>remove_ids.push(note.id),DeletedAnchorPolicy::CollapseToEditStart=>{let point=shift(edit.start,0)?;
a.start=point;
a.end=point;
},DeletedAnchorPolicy::Reject=>return Err(NoteError::OverlappingEdit)}
  }
  staged.retain(|note|!remove_ids.contains(&note.id));
self.notes=staged;
Ok(())
 }
 pub fn numbered(&self,section_starts:&[usize])->Vec<NumberedNote>{
  let mut notes=self.notes.clone();
notes.sort_by_key(|n|(n.anchor.start,n.anchor.end,n.id));

  let mut foot=0u32;
let mut end=0u32;
let mut current_section=0usize;
let mut out=Vec::with_capacity(notes.len());

  for note in notes{
   if self.restart_each_section{let section=section_starts.iter().filter(|start|**start<=note.anchor.start).count();
if section!=current_section{foot=0;
end=0;
current_section=section;
}}
   let number=match note.kind{NoteKind::Footnote=>{foot=foot.saturating_add(1);
foot},NoteKind::Endnote=>{end=end.saturating_add(1);
end}};

   out.push(NumberedNote{id:note.id,kind:note.kind,number,marker:format_number(number,self.format),anchor:note.anchor,text:note.text});

  }out
 }
 pub fn validate(&self,document_len:usize)->Result<(),NoteError>{
  if self.notes.len()>MAX_NOTES{return Err(NoteError::TooManyNotes);
}
  let mut ids=std::collections::BTreeSet::new();
let mut bytes=0usize;

  for n in &self.notes{if !ids.insert(n.id)||n.anchor.start>n.anchor.end||n.anchor.end>document_len{return Err(NoteError::InvalidAnchor);
}if n.text.trim().is_empty()||n.text.len()>MAX_NOTE_BYTES{return Err(NoteError::InvalidText);
}bytes=bytes.saturating_add(n.text.len());
}
  if bytes>MAX_TOTAL_NOTE_BYTES{Err(NoteError::ResourceLimit)}else{Ok(())}
 }
}
fn shift(value:usize,delta:i128)->Result<usize,NoteError>{let result=value as i128+delta;
if result<0||result>usize::MAX as i128{Err(NoteError::ResourceLimit)}else{Ok(result as usize)}}
fn format_number(n:u32,format:NoteNumberFormat)->String{match format{NoteNumberFormat::Decimal=>n.to_string(),NoteNumberFormat::DecimalLeadingZero=>format!("{n:02}"),NoteNumberFormat::LowerRoman=>roman(n).to_lowercase(),NoteNumberFormat::UpperRoman=>roman(n),NoteNumberFormat::LowerAlpha=>alpha(n).to_lowercase(),NoteNumberFormat::UpperAlpha=>alpha(n)}}
fn roman(mut n:u32)->String{if n==0||n>3999{return n.to_string();
}let pairs=[(1000,"M"),(900,"CM"),(500,"D"),(400,"CD"),(100,"C"),(90,"XC"),(50,"L"),(40,"XL"),(10,"X"),(9,"IX"),(5,"V"),(4,"IV"),(1,"I")];
let mut out=String::new();
for(v,s)in pairs{while n>=v{out.push_str(s);
n-=v;
}}out}
fn alpha(mut n:u32)->String{if n==0{return "0".into();
}let mut chars=Vec::new();
while n>0{n-=1;
chars.push((b'A'+(n%26)as u8)as char);
n/=26;
}chars.iter().rev().collect()}
#[cfg(test)]mod tests{
 use super::*;

 #[test]fn adds_and_numbers_footnotes_and_endnotes_independently(){let mut s=NoteStore::default();
s.add(NoteKind::Footnote,10..12,"first".into(),100).unwrap();
s.add(NoteKind::Endnote,20..21,"second".into(),100).unwrap();
s.add(NoteKind::Footnote,30..31,"third".into(),100).unwrap();
let n=s.numbered(&[]);
assert_eq!(n.iter().map(|v|v.marker.as_str()).collect::<Vec<_>>(),vec!["1","1","2"]);
}
 #[test]fn applies_edits_to_later_anchors(){let mut s=NoteStore::default();
let id=s.add(NoteKind::Footnote,40..45,"note".into(),100).unwrap();
s.apply_edit(10..20,5,DeletedAnchorPolicy::Reject).unwrap();
assert_eq!(s.notes()[0].anchor,NoteAnchor{start:35,end:40});
assert_eq!(s.notes()[0].id,id);
}
 #[test]fn overlapping_edits_can_remove_or_collapse_notes(){let mut s=NoteStore::default();
s.add(NoteKind::Footnote,10..15,"remove".into(),100).unwrap();
s.add(NoteKind::Footnote,30..35,"collapse".into(),100).unwrap();
s.apply_edit(12..32,3,DeletedAnchorPolicy::CollapseToEditStart).unwrap();
assert!(s.notes().iter().all(|n|n.anchor.start==n.anchor.end));
}
 #[test]fn reject_policy_is_transactional(){let mut s=NoteStore::default();
s.add(NoteKind::Footnote,10..15,"note".into(),100).unwrap();
let before=s.clone();
assert_eq!(s.apply_edit(12..14,1,DeletedAnchorPolicy::Reject),Err(NoteError::OverlappingEdit));
assert_eq!(s,before);
}
 #[test]fn validates_text_and_document_bounds(){let mut s=NoteStore::default();
assert_eq!(s.add(NoteKind::Footnote,0..101,"x".into(),100),Err(NoteError::InvalidAnchor));
assert_eq!(s.add(NoteKind::Footnote,0..1," ".into(),100),Err(NoteError::InvalidText));
}
 #[test]fn numbering_can_restart_at_section_boundaries(){let mut s=NoteStore::default();
s.set_numbering(NoteNumberFormat::UpperRoman,true);
s.add(NoteKind::Footnote,10..11,"a".into(),100).unwrap();
s.add(NoteKind::Footnote,60..61,"b".into(),100).unwrap();
let n=s.numbered(&[0,50]);
assert_eq!(n[0].marker,"I");
assert_eq!(n[1].marker,"I");
}
}
