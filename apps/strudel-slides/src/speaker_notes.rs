//! Structured speaker notes and rehearsal cues for StrudelSlides.
use std::time::Duration;

#[derive(Debug,Clone,PartialEq,Eq)]pub enum NoteBlock{Paragraph(String),Pause{milliseconds:u32},Cue{label:String}}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct ParsedNotes{pub blocks:Vec<NoteBlock>,pub word_count:usize,pub estimated_speech_ms:u64}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum NotesError{InvalidPause{line:usize},EmptyCue{line:usize},TooManyBlocks{limit:usize},TextLimit{limit:usize}}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct NotesOptions{pub words_per_minute:u16,pub max_blocks:usize,pub max_text_bytes:usize}
impl Default for NotesOptions{fn default()->Self{Self{words_per_minute:130,max_blocks:2000,max_text_bytes:256*1024}}}
pub fn parse_notes(source:&str,o:NotesOptions)->Result<ParsedNotes,NotesError>{
 if source.len()>o.max_text_bytes{return Err(NotesError::TextLimit{limit:o.max_text_bytes});
}
 let mut blocks=Vec::new();
let mut paragraph=String::new();
let mut words=0usize;
let mut pauses=0u64;

 let flush=|p:&mut String,b:&mut Vec<NoteBlock>,w:&mut usize|{let s=p.trim();
if !s.is_empty(){*w+=s.split_whitespace().count();
b.push(NoteBlock::Paragraph(s.to_owned()));
}p.clear();
};

 for (i,line) in source.lines().enumerate(){let t=line.trim();

  if let Some(v)=t.strip_prefix("[pause:").and_then(|v|v.strip_suffix(']')){flush(&mut paragraph,&mut blocks,&mut words);
let ms=v.parse::<u32>().ok().filter(|v|*v>0).ok_or(NotesError::InvalidPause{line:i+1})?;
pauses=pauses.saturating_add(ms as u64);
blocks.push(NoteBlock::Pause{milliseconds:ms});
}
  else if let Some(v)=t.strip_prefix("[cue:").and_then(|v|v.strip_suffix(']')){flush(&mut paragraph,&mut blocks,&mut words);
if v.trim().is_empty(){return Err(NotesError::EmptyCue{line:i+1});
}blocks.push(NoteBlock::Cue{label:v.trim().to_owned()});
}
  else if t.is_empty(){flush(&mut paragraph,&mut blocks,&mut words);
}else{if !paragraph.is_empty(){paragraph.push(' ');
}paragraph.push_str(t);
}
  if blocks.len()>o.max_blocks{return Err(NotesError::TooManyBlocks{limit:o.max_blocks});
}
 }
 flush(&mut paragraph,&mut blocks,&mut words);
if blocks.len()>o.max_blocks{return Err(NotesError::TooManyBlocks{limit:o.max_blocks});
}
 let speech=if o.words_per_minute==0{0}else{(words as u64).saturating_mul(60_000)/(o.words_per_minute as u64)};

 Ok(ParsedNotes{blocks,word_count:words,estimated_speech_ms:speech.saturating_add(pauses)})
}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct RehearsalClock{elapsed_ms:u64,paused:bool}
impl Default for RehearsalClock{fn default()->Self{Self{elapsed_ms:0,paused:true}}}
impl RehearsalClock{pub fn elapsed(&self)->Duration{Duration::from_millis(self.elapsed_ms)}pub fn is_paused(&self)->bool{self.paused}pub fn start(&mut self){self.paused=false;
}pub fn pause(&mut self){self.paused=true;
}pub fn reset(&mut self){self.elapsed_ms=0;
self.paused=true;
}pub fn advance(&mut self,ms:u64){if !self.paused{self.elapsed_ms=self.elapsed_ms.saturating_add(ms);
}}pub fn elapsed_ms(&self)->u64{self.elapsed_ms}}
#[cfg(test)]mod tests{use super::*;

#[test]fn paragraphs_and_word_count(){let r=parse_notes("First line\ncontinues here\n\nSecond paragraph",NotesOptions::default()).unwrap();
assert_eq!(r.word_count,6);
assert_eq!(r.blocks.len(),2);
}
#[test]fn cues_and_pauses(){let r=parse_notes("Welcome\n[pause:1500]\n[cue:Show the chart]",NotesOptions::default()).unwrap();
assert_eq!(r.blocks[1],NoteBlock::Pause{milliseconds:1500});
assert_eq!(r.blocks[2],NoteBlock::Cue{label:"Show the chart".into()});
}
#[test]fn invalid_pause(){assert_eq!(parse_notes("[pause:soon]",NotesOptions::default()),Err(NotesError::InvalidPause{line:1}));
}
#[test]fn empty_cue(){assert_eq!(parse_notes("[cue: ]",NotesOptions::default()),Err(NotesError::EmptyCue{line:1}));
}
#[test]fn bounded_text(){let o=NotesOptions{max_text_bytes:2,..Default::default()};
assert_eq!(parse_notes("long",o),Err(NotesError::TextLimit{limit:2}));
}
#[test]fn clock_pauses(){let mut c=RehearsalClock::default();
c.advance(10);
c.start();
c.advance(50);
c.pause();
c.advance(10);
assert_eq!(c.elapsed_ms(),50);
}
}