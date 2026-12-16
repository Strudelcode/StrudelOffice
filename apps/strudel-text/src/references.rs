//! Footnotes, endnotes, bookmarks, citations and cross-reference resolution.
pub const MAX_REFERENCES:usize=50_000;
pub const MAX_REFERENCE_TEXT_BYTES:usize=8_192;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum NoteKind{Footnote,Endnote}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum CitationStyle{Apa,Mla,Chicago}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum ReferenceKind{Heading,Bookmark,Footnote,Endnote,Figure,Table}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct NoteReference{pub id:u64,pub kind:NoteKind,pub anchor:usize,pub body:String,pub author:String}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct Bookmark{pub id:u64,pub name:String,pub range:std::ops::Range<usize>}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct CitationSource{pub id:u64,pub author:String,pub title:String,pub publisher:String,pub year:Option<u16>,pub url:String,pub accessed:String}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct Citation{pub id:u64,pub source_id:u64,pub anchor:usize,pub page:Option<String>}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct CrossReference{pub id:u64,pub kind:ReferenceKind,pub target_id:u64,pub anchor:usize,pub display:String}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum ReferenceError{InvalidText,InvalidAnchor,DuplicateName,MissingReference,ResourceLimit,InvalidYear}
impl std::fmt::Display for ReferenceError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidText=>"reference text is invalid",Self::InvalidAnchor=>"reference anchor is invalid",Self::DuplicateName=>"bookmark name already exists",Self::MissingReference=>"reference target does not exist",Self::ResourceLimit=>"reference collection exceeds configured limits",Self::InvalidYear=>"citation year is invalid"})}}
impl std::error::Error for ReferenceError{}
fn validate_text(value:&str)->Result<(),ReferenceError>{if value.trim().is_empty()||value.len()>MAX_REFERENCE_TEXT_BYTES{Err(ReferenceError::InvalidText)}else{Ok(())}}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct ReferenceStore{
 pub notes:Vec<NoteReference>,pub bookmarks:Vec<Bookmark>,pub sources:Vec<CitationSource>,
 pub citations:Vec<Citation>,pub cross_references:Vec<CrossReference>,next_id:u64,
}
impl ReferenceStore{
 fn next_id(&mut self)->Result<u64,ReferenceError>{
  if self.notes.len()+self.bookmarks.len()+self.sources.len()+self.citations.len()+self.cross_references.len()>=MAX_REFERENCES{return Err(ReferenceError::ResourceLimit);}
  self.next_id=self.next_id.checked_add(1).ok_or(ReferenceError::ResourceLimit)?;Ok(self.next_id)
 }
 pub fn add_note(&mut self,kind:NoteKind,anchor:usize,body:impl Into<String>,author:impl Into<String>)->Result<u64,ReferenceError>{
  let body=body.into();let author=author.into();validate_text(&body)?;validate_text(&author)?;let id=self.next_id()?;
  self.notes.push(NoteReference{id,kind,anchor,body,author});Ok(id)
 }
 pub fn update_note(&mut self,id:u64,body:impl Into<String>)->Result<(),ReferenceError>{
  let body=body.into();validate_text(&body)?;self.notes.iter_mut().find(|note|note.id==id).ok_or(ReferenceError::MissingReference)?.body=body;Ok(())
 }
 pub fn add_bookmark(&mut self,name:impl Into<String>,range:std::ops::Range<usize>)->Result<u64,ReferenceError>{
  let name=name.into().trim().to_owned();validate_text(&name)?;if range.start>range.end{return Err(ReferenceError::InvalidAnchor);}
  if self.bookmarks.iter().any(|item|item.name.eq_ignore_ascii_case(&name)){return Err(ReferenceError::DuplicateName);}
  let id=self.next_id()?;self.bookmarks.push(Bookmark{id,name,range});Ok(id)
 }
 pub fn bookmark(&self,name:&str)->Option<&Bookmark>{self.bookmarks.iter().find(|item|item.name.eq_ignore_ascii_case(name))}
 pub fn add_source(&mut self,source:CitationSource)->Result<u64,ReferenceError>{
  validate_text(&source.author)?;validate_text(&source.title)?;
  if source.publisher.len()>MAX_REFERENCE_TEXT_BYTES||source.url.len()>MAX_REFERENCE_TEXT_BYTES||source.accessed.len()>128{return Err(ReferenceError::InvalidText);}
  if source.year.is_some_and(|year|!(1000..=9999).contains(&year)){return Err(ReferenceError::InvalidYear);}
  let id=self.next_id()?;self.sources.push(CitationSource{id,..source});Ok(id)
 }
 pub fn cite(&mut self,source_id:u64,anchor:usize,page:Option<String>)->Result<u64,ReferenceError>{
  if !self.sources.iter().any(|source|source.id==source_id){return Err(ReferenceError::MissingReference);}
  if page.as_ref().is_some_and(|page|page.len()>32){return Err(ReferenceError::InvalidText);}
  let id=self.next_id()?;self.citations.push(Citation{id,source_id,anchor,page});Ok(id)
 }
 pub fn add_cross_reference(&mut self,kind:ReferenceKind,target_id:u64,anchor:usize,display:impl Into<String>)->Result<u64,ReferenceError>{
  let display=display.into();validate_text(&display)?;
  let exists=match kind{ReferenceKind::Bookmark=>self.bookmarks.iter().any(|item|item.id==target_id),ReferenceKind::Footnote|ReferenceKind::Endnote=>self.notes.iter().any(|item|item.id==target_id),_=>true};
  if !exists{return Err(ReferenceError::MissingReference);}let id=self.next_id()?;
  self.cross_references.push(CrossReference{id,kind,target_id,anchor,display});Ok(id)
 }
 pub fn remove_note(&mut self,id:u64)->bool{let len=self.notes.len();self.notes.retain(|note|note.id!=id);self.cross_references.retain(|reference|reference.target_id!=id);len!=self.notes.len()}
 pub fn bibliography(&self,style:CitationStyle)->String{
  let mut sources=self.sources.iter().collect::<Vec<_>>();sources.sort_by(|a,b|a.author.to_lowercase().cmp(&b.author.to_lowercase()).then_with(||a.year.cmp(&b.year)));
  let mut output=String::new();for source in sources{let year=source.year.map_or("n.d.".into(),|year|year.to_string());let line=match style{
   CitationStyle::Apa=>format!("{}. ({}). {}. {}. {}",source.author,year,source.title,source.publisher,source.url),
   CitationStyle::Mla=>format!("{}. \"{}\". {}, {}. {}",source.author,source.title,source.publisher,year,source.url),
   CitationStyle::Chicago=>format!("{} ({}). {}. {}. {}",source.author,year,source.title,source.publisher,source.url),
  };output.push_str(line.trim_end_matches(' '));output.push('\n');}output
 }
 pub fn citation_text(&self,id:u64,style:CitationStyle)->Result<String,ReferenceError>{
  let citation=self.citations.iter().find(|citation|citation.id==id).ok_or(ReferenceError::MissingReference)?;
  let source=self.sources.iter().find(|source|source.id==citation.source_id).ok_or(ReferenceError::MissingReference)?;
  let year=source.year.map_or("n.d.".into(),|year|year.to_string());
  Ok(match style{CitationStyle::Apa=>format!("({}, {})",source.author,year),CitationStyle::Mla=>format!("({})",source.author),CitationStyle::Chicago=>format!("{} {}",source.author,year)})
 }
 pub fn numbered_notes(&self)->Vec<(usize,&NoteReference)>{let mut notes=self.notes.iter().collect::<Vec<_>>();notes.sort_by_key(|note|note.anchor);notes.into_iter().enumerate().map(|(index,note)|(index+1,note)).collect()}
 pub fn apply_text_edit(&mut self,range:std::ops::Range<usize>,inserted:usize){
  let shift=|position:usize|{if position<=range.start{position}else if position>=range.end{if inserted>=range.end-range.start{position+inserted-(range.end-range.start)}else{position.saturating_sub((range.end-range.start)-inserted)}}else{range.start+inserted}};
  for note in &mut self.notes{note.anchor=shift(note.anchor);}for citation in &mut self.citations{citation.anchor=shift(citation.anchor);}for reference in &mut self.cross_references{reference.anchor=shift(reference.anchor);}
  for bookmark in &mut self.bookmarks{bookmark.range.start=shift(bookmark.range.start);bookmark.range.end=shift(bookmark.range.end).max(bookmark.range.start);}
 }
}
#[cfg(test)]mod tests{
 use super::*;fn source()->CitationSource{CitationSource{id:0,author:"Ada Lovelace".into(),title:"Notes".into(),publisher:"Publisher".into(),year:Some(1843),url:"https://example.com".into(),accessed:String::new()}}
 #[test]fn creates_and_updates_footnotes(){let mut s=ReferenceStore::default();let id=s.add_note(NoteKind::Footnote,10,"A note","Author").unwrap();s.update_note(id,"Updated note").unwrap();assert_eq!(s.notes[0].body,"Updated note");}
 #[test]fn bookmarks_are_case_insensitive_and_unique(){let mut s=ReferenceStore::default();s.add_bookmark("Introduction",0..10).unwrap();assert!(s.bookmark("introduction").is_some());assert_eq!(s.add_bookmark("INTRODUCTION",10..20),Err(ReferenceError::DuplicateName));}
 #[test]fn citations_resolve_to_sources(){let mut s=ReferenceStore::default();let source=s.add_source(source()).unwrap();let citation=s.cite(source,20,None).unwrap();assert_eq!(s.citation_text(citation,CitationStyle::Apa).unwrap(),"(Ada Lovelace, 1843)");}
 #[test]fn bibliography_formats_sources(){let mut s=ReferenceStore::default();s.add_source(source()).unwrap();assert!(s.bibliography(CitationStyle::Mla).contains("Notes"));}
 #[test]fn cross_references_require_valid_bookmark_targets(){let mut s=ReferenceStore::default();assert_eq!(s.add_cross_reference(ReferenceKind::Bookmark,10,0,"Intro"),Err(ReferenceError::MissingReference));let id=s.add_bookmark("Intro",0..10).unwrap();assert!(s.add_cross_reference(ReferenceKind::Bookmark,id,20,"Introduction").is_ok());}
 #[test]fn numbered_notes_follow_document_order(){let mut s=ReferenceStore::default();s.add_note(NoteKind::Footnote,30,"Second","A").unwrap();s.add_note(NoteKind::Footnote,10,"First","A").unwrap();assert_eq!(s.numbered_notes()[0].1.body,"First");}
 #[test]fn edits_shift_note_and_bookmark_anchors(){let mut s=ReferenceStore::default();s.add_note(NoteKind::Footnote,20,"Note","A").unwrap();s.add_bookmark("Section",10..30).unwrap();s.apply_text_edit(0..0,5);assert_eq!(s.notes[0].anchor,25);assert_eq!(s.bookmarks[0].range,15..35);}
 #[test]fn rejects_invalid_citation_years(){let mut s=ReferenceStore::default();let mut invalid=source();invalid.year=Some(999);assert_eq!(s.add_source(invalid),Err(ReferenceError::InvalidYear));}
}
