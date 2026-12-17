//! Offline bibliography source catalog and deterministic citation rendering.
use std::collections::BTreeMap;

pub const MAX_SOURCES:usize=20_000;

pub const MAX_AUTHORS:usize=32;

pub const MAX_FIELD_BYTES:usize=16*1024;

pub const MAX_CITATION_GROUP:usize=64;

#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum SourceKind{Book,JournalArticle,MagazineArticle,Website,Report,Thesis,ConferencePaper}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum CitationStyle{Apa7,Mla9,ChicagoAuthorDate,Ieee}
#[derive(Debug,Clone,PartialEq,Eq,PartialOrd,Ord)]pub struct Person{pub family:String,pub given:String}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct Source{
 pub id:u64,pub kind:SourceKind,pub title:String,pub authors:Vec<Person>,pub year:Option<u16>,
 pub container:Option<String>,pub publisher:Option<String>,pub volume:Option<String>,pub issue:Option<String>,
 pub pages:Option<String>,pub doi:Option<String>,pub url:Option<String>,pub accessed:Option<String>,
}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct Citation{pub source_ids:Vec<u64>,pub prefix:String,pub locator:Option<String>,pub suffix:String}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum BibliographyError{MissingSource,DuplicateSource,InvalidField,TooManySources,TooManyAuthors,InvalidCitation,IdExhausted}
impl std::fmt::Display for BibliographyError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::MissingSource=>"bibliography source does not exist",Self::DuplicateSource=>"bibliography source identifier already exists",Self::InvalidField=>"bibliography source field is invalid",Self::TooManySources=>"bibliography source limit exceeded",Self::TooManyAuthors=>"author count limit exceeded",Self::InvalidCitation=>"citation is invalid",Self::IdExhausted=>"source identifier space exhausted"})}}
impl std::error::Error for BibliographyError{}
#[derive(Debug,Clone,PartialEq,Eq,Default)]pub struct Bibliography{sources:BTreeMap<u64,Source>,next_id:u64,citation_order:Vec<u64>}
impl Bibliography{
 pub fn sources(&self)->impl Iterator<Item=&Source>{self.sources.values()}
 pub fn add(&mut self,mut source:Source)->Result<u64,BibliographyError>{
  if self.sources.len()>=MAX_SOURCES{return Err(BibliographyError::TooManySources);
}validate_source(&source)?;

  if source.id==0{let next=self.next_id.max(1);
source.id=next;
self.next_id=next.checked_add(1).ok_or(BibliographyError::IdExhausted)?;
}
  if self.sources.contains_key(&source.id){return Err(BibliographyError::DuplicateSource);
}self.next_id=self.next_id.max(source.id.saturating_add(1));
let id=source.id;
self.sources.insert(id,source);
Ok(id)
 }
 pub fn update(&mut self,source:Source)->Result<(),BibliographyError>{validate_source(&source)?;
if !self.sources.contains_key(&source.id){return Err(BibliographyError::MissingSource);
}self.sources.insert(source.id,source);
Ok(())}
 pub fn remove(&mut self,id:u64)->Result<Source,BibliographyError>{self.citation_order.retain(|v|*v!=id);
self.sources.remove(&id).ok_or(BibliographyError::MissingSource)}
 pub fn source(&self,id:u64)->Option<&Source>{self.sources.get(&id)}
 pub fn cite(&mut self,citation:&Citation)->Result<String,BibliographyError>{self.cite_with_style(citation,CitationStyle::Apa7)}
 pub fn cite_with_style(&mut self,citation:&Citation,style:CitationStyle)->Result<String,BibliographyError>{
  if citation.source_ids.is_empty()||citation.source_ids.len()>MAX_CITATION_GROUP||citation.prefix.len()>MAX_FIELD_BYTES||citation.suffix.len()>MAX_FIELD_BYTES||citation.locator.as_ref().is_some_and(|v|v.len()>MAX_FIELD_BYTES){return Err(BibliographyError::InvalidCitation);
}
  let mut seen=std::collections::BTreeSet::new();
if citation.source_ids.iter().any(|id|!seen.insert(*id)){return Err(BibliographyError::InvalidCitation);
}
  let sources=citation.source_ids.iter().map(|id|self.sources.get(id).ok_or(BibliographyError::MissingSource)).collect::<Result<Vec<_>,_>>()?;

  for id in &citation.source_ids{if !self.citation_order.contains(id){self.citation_order.push(*id);
}}
  Ok(render_citation(&sources,citation,style,&self.citation_order))
 }
 pub fn render_bibliography(&self,style:CitationStyle)->Vec<(u64,String)>{
  let mut ids:Vec<u64>=self.sources.keys().copied().collect();

  if style==CitationStyle::Ieee{ids=self.citation_order.clone();
for id in self.sources.keys(){if !ids.contains(id){ids.push(*id);
}}}
  else{ids.sort_by(|a,b|sort_key(&self.sources[a]).cmp(&sort_key(&self.sources[b])));
}
  ids.into_iter().enumerate().filter_map(|(index,id)|self.sources.get(&id).map(|s|{let entry=render_entry(s,style);
(id,if style==CitationStyle::Ieee{format!("[{}] {}",index+1,entry)}else{entry})})).collect()
 }
 pub fn validate(&self)->Result<(),BibliographyError>{if self.sources.len()>MAX_SOURCES{return Err(BibliographyError::TooManySources);
}for source in self.sources.values(){validate_source(source)?;
}if self.citation_order.iter().any(|id|!self.sources.contains_key(id)){return Err(BibliographyError::MissingSource);
}Ok(())}
}
fn validate_source(s:&Source)->Result<(),BibliographyError>{
 if s.title.trim().is_empty()||s.title.len()>MAX_FIELD_BYTES||s.authors.len()>MAX_AUTHORS||s.year.is_some_and(|y|y<1000||y>9999){return Err(if s.authors.len()>MAX_AUTHORS{BibliographyError::TooManyAuthors}else{BibliographyError::InvalidField});
}
 let fields=[s.container.as_deref(),s.publisher.as_deref(),s.volume.as_deref(),s.issue.as_deref(),s.pages.as_deref(),s.doi.as_deref(),s.url.as_deref(),s.accessed.as_deref()];

 if fields.iter().flatten().any(|v|v.len()>MAX_FIELD_BYTES){return Err(BibliographyError::InvalidField);
}
 if s.authors.iter().any(|p|p.family.trim().is_empty()||p.family.len()>MAX_FIELD_BYTES||p.given.len()>MAX_FIELD_BYTES){return Err(BibliographyError::InvalidField);
}
 Ok(())
}
fn sort_key(s:&Source)->(String,String,u16){(s.authors.first().map(|p|p.family.to_lowercase()).unwrap_or_default(),s.title.to_lowercase(),s.year.unwrap_or(0))}
fn authors_apa(authors:&[Person])->String{match authors.len(){0=>"".into(),1=>format!("{}, {}",authors[0].family,initials(&authors[0].given)),2=>format!("{} & {}",author_apa(&authors[0]),author_apa(&authors[1])),n if n<=20=>format!("{} & {}",authors[..n-1].iter().map(author_apa).collect::<Vec<_>>().join(", "),author_apa(&authors[n-1])),_=>format!("{} … {}",author_apa(&authors[0]),author_apa(&authors[authors.len()-1]))}}
fn author_apa(p:&Person)->String{format!("{}, {}",p.family,initials(&p.given))}
fn initials(given:&str)->String{given.split_whitespace().filter_map(|part|part.chars().next()).map(|c|format!("{c}.")).collect::<Vec<_>>().join(" ")}
fn authors_mla(authors:&[Person])->String{match authors.len(){0=>"".into(),1=>format!("{}, {}",authors[0].family,authors[0].given),2=>format!("{}, {} and {}",authors[0].family,authors[0].given,full_name(&authors[1])),_=>format!("{}, {} et al.",authors[0].family,authors[0].given)}}
fn full_name(p:&Person)->String{format!("{} {}",p.given,p.family)}
fn render_citation(sources:&[&Source],c:&Citation,style:CitationStyle,order:&[u64])->String{
 let parts=sources.iter().map(|s|{
  let author=s.authors.first().map(|p|p.family.as_str()).unwrap_or("Unknown");

  let year=s.year.map(|y|y.to_string()).unwrap_or("n.d.".into());

  match style{CitationStyle::Mla9=>author.to_string(),_=>format!("{author}, {year}")}
 }).collect::<Vec<_>>().join(";
 ");

 let mut body=match style{
  CitationStyle::Ieee=>{let numbers=c.source_ids.iter().filter_map(|id|order.iter().position(|v|v==id).map(|i|(i+1).to_string())).collect::<Vec<_>>().join(", ");
format!("[{numbers}]")},
  CitationStyle::Mla9=>format!("({}
{})",parts,c.locator.as_ref().map(|v|format!(" {v}")).unwrap_or_default()),
  CitationStyle::Apa7|CitationStyle::ChicagoAuthorDate=>format!("({}
{})",parts,c.locator.as_ref().map(|v|format!(", {v}")).unwrap_or_default()),
 };

 if !c.prefix.is_empty(){body=format!("{} {}",c.prefix,body);
}if !c.suffix.is_empty(){body=format!("{} {}",body,c.suffix);
}body
}
fn render_entry(s:&Source,style:CitationStyle)->String{
 let year=s.year.map(|y|y.to_string()).unwrap_or("n.d.".into());

 let title=s.title.trim();

 match style{
  CitationStyle::Apa7=>{let authors=authors_apa(&s.authors);
match s.kind{
   SourceKind::Book=>format!("{authors} ({year}). *{title}*. {}.",s.publisher.as_deref().unwrap_or("")),
   SourceKind::JournalArticle|SourceKind::MagazineArticle=>format!("{authors} ({year}). {title}. *{}*, {}
{}.",s.container.as_deref().unwrap_or(""),s.volume.as_deref().unwrap_or(""),s.issue.as_ref().map(|v|format!("({v})")).unwrap_or_default()),
   _=>format!("{authors} ({year}). *{title}*. {}",s.publisher.as_deref().or(s.container.as_deref()).or(s.url.as_deref()).unwrap_or("")),
  }},
  CitationStyle::Mla9=>format!("{}. “{}.” *{}*, {}.",authors_mla(&s.authors),title,s.container.as_deref().or(s.publisher.as_deref()).unwrap_or(""),year),
  CitationStyle::ChicagoAuthorDate=>format!("{}. {}. “{}.” {}.",s.authors.first().map(|p|format!("{}, {}",p.family,p.given)).unwrap_or_default(),year,title,s.container.as_deref().or(s.publisher.as_deref()).unwrap_or("")),
  CitationStyle::Ieee=>format!("{} “{},” {}.",s.authors.iter().map(full_name).collect::<Vec<_>>().join(", "),title,s.container.as_deref().or(s.publisher.as_deref()).unwrap_or("")),
 }
}
#[cfg(test)]mod tests{
 use super::*;

 fn source()->Source{Source{id:0,kind:SourceKind::Book,title:"A Practical Example".into(),authors:vec![Person{family:"Hölzl".into(),given:"Juri".into()}],year:Some(2026),container:None,publisher:Some("Strudel Press".into()),volume:None,issue:None,pages:None,doi:None,url:None,accessed:None}}
 #[test]fn assigns_stable_source_ids_and_renders_multiple_styles(){let mut b=Bibliography::default();
let id=b.add(source()).unwrap();
assert_eq!(id,1);
let apa=b.render_bibliography(CitationStyle::Apa7);
assert!(apa[0].1.contains("Hölzl, J."));
assert!(b.render_bibliography(CitationStyle::Mla9)[0].1.contains("A Practical Example"));
}
 #[test]fn in_text_citations_track_cited_order_for_ieee(){let mut b=Bibliography::default();
let first=b.add(source()).unwrap();
let mut second=source();
second.id=0;
second.title="Another Work".into();
let second=b.add(second).unwrap();
let c=Citation{source_ids:vec![second,first],prefix:"see".into(),locator:Some("p. 12".into()),suffix:"".into()};
assert!(b.cite(&c).unwrap().starts_with("see ("));
let entries=b.render_bibliography(CitationStyle::Ieee);
assert_eq!(entries[0].0,second);
}
 #[test]fn missing_sources_are_rejected(){let mut b=Bibliography::default();
assert_eq!(b.cite(&Citation{source_ids:vec![42],prefix:String::new(),locator:None,suffix:String::new()}),Err(BibliographyError::MissingSource));
}
 #[test]fn updates_and_removals_keep_catalog_consistent(){let mut b=Bibliography::default();
let id=b.add(source()).unwrap();
let mut s=b.source(id).unwrap().clone();
s.title="Updated".into();
b.update(s).unwrap();
assert_eq!(b.remove(id).unwrap().title,"Updated");
assert!(b.validate().is_ok());
}
 #[test]fn rejects_oversized_and_empty_source_fields(){let mut b=Bibliography::default();
let mut s=source();
s.title=String::new();
assert_eq!(b.add(s),Err(BibliographyError::InvalidField));
}
 #[test]fn validates_author_count(){let mut b=Bibliography::default();
let mut s=source();
s.authors=vec![Person{family:"A".into(),given:"B".into()};
MAX_AUTHORS+1];
assert_eq!(b.add(s),Err(BibliographyError::TooManyAuthors));
}
}

#[cfg(test)]mod citation_style_tests{
 use super::*;

 fn entry(title:&str)->Source{Source{id:0,kind:SourceKind::Book,title:title.into(),authors:vec![Person{family:"Hölzl".into(),given:"Juri".into()}],year:Some(2026),container:None,publisher:Some("Strudel Press".into()),volume:None,issue:None,pages:None,doi:None,url:None,accessed:None}}
 #[test]fn citation_styles_render_locators_and_ieee_numbers(){let mut b=Bibliography::default();
let a=b.add(entry("Alpha")).unwrap();
let z=b.add(entry("Zulu")).unwrap();
let c=Citation{source_ids:vec![z],prefix:String::new(),locator:Some("p. 7".into()),suffix:String::new()};
assert!(b.cite_with_style(&c,CitationStyle::Mla9).unwrap().contains("p. 7"));
assert_eq!(b.cite_with_style(&c,CitationStyle::Ieee).unwrap(),"[1]");
let c2=Citation{source_ids:vec![a],prefix:"see".into(),locator:None,suffix:"also".into()};
assert_eq!(b.cite_with_style(&c2,CitationStyle::Ieee).unwrap(),"see [2] also");
}
}

#[cfg(test)]mod citation_transaction_tests{
 use super::*;

 #[test]fn failed_citations_do_not_change_ieee_order(){let mut b=Bibliography::default();
let mut source=Source{id:0,kind:SourceKind::Book,title:"A".into(),authors:vec![],year:Some(2026),container:None,publisher:None,volume:None,issue:None,pages:None,doi:None,url:None,accessed:None};
let id=b.add(source.clone()).unwrap();
let bad=Citation{source_ids:vec![id,999],prefix:String::new(),locator:None,suffix:String::new()};
assert_eq!(b.cite_with_style(&bad,CitationStyle::Ieee),Err(BibliographyError::MissingSource));
let good=Citation{source_ids:vec![id],prefix:String::new(),locator:None,suffix:String::new()};
assert_eq!(b.cite_with_style(&good,CitationStyle::Ieee).unwrap(),"[1]");
source.id=0;
}
 #[test]fn duplicate_ids_in_one_citation_are_rejected(){let mut b=Bibliography::default();
let s=Source{id:0,kind:SourceKind::Book,title:"A".into(),authors:vec![],year:None,container:None,publisher:None,volume:None,issue:None,pages:None,doi:None,url:None,accessed:None};
let id=b.add(s).unwrap();
let c=Citation{source_ids:vec![id,id],prefix:String::new(),locator:None,suffix:String::new()};
assert_eq!(b.cite(&c),Err(BibliographyError::InvalidCitation));
}
}

#[cfg(test)]mod ieee_bibliography_number_tests{
 use super::*;

 #[test]fn ieee_entries_are_numbered_in_citation_order(){let mut b=Bibliography::default();
let source=|title:&str|Source{id:0,kind:SourceKind::Book,title:title.into(),authors:vec![],year:Some(2026),container:None,publisher:None,volume:None,issue:None,pages:None,doi:None,url:None,accessed:None};
let a=b.add(source("A")).unwrap();
let z=b.add(source("Z")).unwrap();
b.cite_with_style(&Citation{source_ids:vec![z],prefix:String::new(),locator:None,suffix:String::new()},CitationStyle::Ieee).unwrap();
b.cite_with_style(&Citation{source_ids:vec![a],prefix:String::new(),locator:None,suffix:String::new()},CitationStyle::Ieee).unwrap();
let entries=b.render_bibliography(CitationStyle::Ieee);
assert_eq!(entries[0].0,z);
assert!(entries[0].1.starts_with("[1] "));
assert!(entries[1].1.starts_with("[2] "));
}
}
