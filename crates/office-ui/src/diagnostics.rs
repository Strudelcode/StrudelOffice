//! Bounded diagnostic event buffer shared by the desktop applications.
//! Events are intentionally small and contain no document content or paths.
use std::collections::VecDeque;
pub const MAX_EVENTS:usize=2_048;
pub const MAX_MESSAGE_BYTES:usize=1_024;
pub const MAX_COMPONENT_BYTES:usize=64;
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum DiagnosticLevel{Trace,Debug,Info,Warning,Error,Critical}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
pub enum DiagnosticCategory{Startup,Storage,Rendering,Input,Calculation,Import,Export,Recovery,Resource,Platform,Security}
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct DiagnosticEvent{pub sequence:u64,pub timestamp_ms:u64,pub level:DiagnosticLevel,pub category:DiagnosticCategory,pub component:String,pub code:String,pub message:String}
#[derive(Clone,Debug,PartialEq,Eq)]
pub enum DiagnosticError{InvalidComponent,InvalidCode,MessageTooLarge,SequenceExhausted}
#[derive(Clone,Debug)]
pub struct DiagnosticBuffer{events:VecDeque<DiagnosticEvent>,next_sequence:u64,capacity:usize,minimum_level:DiagnosticLevel,dropped:u64}
impl Default for DiagnosticBuffer{fn default()->Self{Self::new(MAX_EVENTS,DiagnosticLevel::Trace)}}
impl DiagnosticBuffer{
 pub fn new(capacity:usize,minimum_level:DiagnosticLevel)->Self{Self{events:VecDeque::new(),next_sequence:1,capacity:capacity.clamp(1,MAX_EVENTS),minimum_level,dropped:0}}
 pub fn push(&mut self,timestamp_ms:u64,level:DiagnosticLevel,category:DiagnosticCategory,component:&str,code:&str,message:&str)->Result<Option<u64>,DiagnosticError>{
  if level<self.minimum_level{return Ok(None)}
  if component.trim().is_empty()||component.len()>MAX_COMPONENT_BYTES{return Err(DiagnosticError::InvalidComponent)}
  if code.trim().is_empty()||code.len()>MAX_COMPONENT_BYTES{return Err(DiagnosticError::InvalidCode)}
  if message.len()>MAX_MESSAGE_BYTES{return Err(DiagnosticError::MessageTooLarge)}
  let sequence=self.next_sequence;self.next_sequence=self.next_sequence.checked_add(1).ok_or(DiagnosticError::SequenceExhausted)?;
  if self.events.len()==self.capacity{self.events.pop_front();self.dropped=self.dropped.saturating_add(1);}
  self.events.push_back(DiagnosticEvent{sequence,timestamp_ms,level,category,component:component.to_owned(),code:code.to_owned(),message:message.to_owned()});
  Ok(Some(sequence))
 }
 pub fn iter(&self)->impl DoubleEndedIterator<Item=&DiagnosticEvent>{self.events.iter()}
 pub fn len(&self)->usize{self.events.len()}
 pub fn is_empty(&self)->bool{self.events.is_empty()}
 pub fn dropped(&self)->u64{self.dropped}
 pub fn set_minimum_level(&mut self,level:DiagnosticLevel){self.minimum_level=level;}
 pub fn clear(&mut self){self.events.clear();self.dropped=0;}
 pub fn since(&self,sequence:u64)->Vec<&DiagnosticEvent>{self.events.iter().filter(|event|event.sequence>sequence).collect()}
 pub fn by_category(&self,category:DiagnosticCategory)->impl Iterator<Item=&DiagnosticEvent>{self.events.iter().filter(move|event|event.category==category)}
 pub fn by_level(&self,minimum:DiagnosticLevel)->impl Iterator<Item=&DiagnosticEvent>{self.events.iter().filter(move|event|event.level>=minimum)}
 pub fn latest_error(&self)->Option<&DiagnosticEvent>{self.events.iter().rev().find(|event|event.level>=DiagnosticLevel::Error)}
 pub fn summary(&self)->DiagnosticSummary{
  let mut summary=DiagnosticSummary{total:self.events.len(),dropped:self.dropped,..Default::default()};
  for event in &self.events{match event.level{DiagnosticLevel::Trace=>summary.trace+=1,DiagnosticLevel::Debug=>summary.debug+=1,DiagnosticLevel::Info=>summary.info+=1,DiagnosticLevel::Warning=>summary.warnings+=1,DiagnosticLevel::Error=>summary.errors+=1,DiagnosticLevel::Critical=>summary.critical+=1}}
  summary
 }
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DiagnosticSummary{pub total:usize,pub dropped:u64,pub trace:usize,pub debug:usize,pub info:usize,pub warnings:usize,pub errors:usize,pub critical:usize}
#[cfg(test)]mod tests{use super::*;
#[test]fn buffer_evicts_oldest_events(){let mut b=DiagnosticBuffer::new(2,DiagnosticLevel::Trace);for n in 0..3{b.push(n,DiagnosticLevel::Info,DiagnosticCategory::Startup,"app","start","ok").unwrap();}assert_eq!(b.len(),2);assert_eq!(b.dropped(),1);assert_eq!(b.iter().next().unwrap().sequence,2);}
#[test]fn minimum_level_filters_without_allocating(){let mut b=DiagnosticBuffer::new(4,DiagnosticLevel::Warning);assert_eq!(b.push(0,DiagnosticLevel::Info,DiagnosticCategory::Input,"app","key","pressed").unwrap(),None);assert!(b.is_empty());}
#[test]fn sensitive_document_data_is_not_required(){let mut b=DiagnosticBuffer::default();b.push(1,DiagnosticLevel::Error,DiagnosticCategory::Storage,"save","IO_01","Atomic save failed").unwrap();assert_eq!(b.latest_error().unwrap().code,"IO_01");}
#[test]fn category_and_level_queries_are_independent(){let mut b=DiagnosticBuffer::default();b.push(1,DiagnosticLevel::Info,DiagnosticCategory::Rendering,"ui","R1","frame").unwrap();b.push(2,DiagnosticLevel::Error,DiagnosticCategory::Storage,"fs","S1","disk").unwrap();assert_eq!(b.by_category(DiagnosticCategory::Storage).count(),1);assert_eq!(b.by_level(DiagnosticLevel::Warning).count(),1);}
#[test]fn invalid_messages_are_rejected(){let mut b=DiagnosticBuffer::default();assert_eq!(b.push(0,DiagnosticLevel::Info,DiagnosticCategory::Startup,"","C","x"),Err(DiagnosticError::InvalidComponent));}
#[test]fn summary_counts_levels(){let mut b=DiagnosticBuffer::default();b.push(1,DiagnosticLevel::Warning,DiagnosticCategory::Platform,"os","W","warning").unwrap();b.push(2,DiagnosticLevel::Critical,DiagnosticCategory::Storage,"fs","C","critical").unwrap();let s=b.summary();assert_eq!(s.warnings,1);assert_eq!(s.critical,1);}
}
