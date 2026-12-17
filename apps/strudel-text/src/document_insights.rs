//! Bounded, offline document analytics for StrudelText.
//! Metrics are descriptive estimates, never a judgment of writing quality.
use std::collections::BTreeMap;

pub const MAX_DOCUMENT_BYTES:usize=2*1024*1024;
pub const MAX_WORDS:usize=200_000;
pub const MAX_KEYWORDS:usize=100;
#[derive(Debug,Clone,PartialEq)]
pub struct DocumentInsights{
 pub characters:usize,pub characters_without_whitespace:usize,pub words:usize,pub unique_words:usize,
 pub paragraphs:usize,pub sentences:usize,pub average_words_per_sentence:f64,pub longest_sentence_words:usize,
 pub reading_minutes:usize,pub speaking_minutes:usize,pub top_words:Vec<(String,usize)>,
 pub heading_count:usize,pub list_item_count:usize,pub link_count:usize,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum InsightsError{DocumentTooLarge,TooManyWords}
impl std::fmt::Display for InsightsError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::DocumentTooLarge=>"document exceeds the analytics size limit",Self::TooManyWords=>"document exceeds the word-analysis limit"})}}
impl std::error::Error for InsightsError{}
fn tokens(text:&str)->impl Iterator<Item=&str>{
 text.split(|c:char|!c.is_alphanumeric()&&c!='\''&&c!='’').filter(|word|!word.is_empty())
}
fn stop_word(word:&str)->bool{
 const STOP:&[&str]=&["the","and","for","with","that","this","from","have","was","were","are","you","your","but","not","can","all","der","die","das","und","oder","mit","für","von","ist","sind","ein","eine","einer","den","dem","im","in","zu","auf","nicht","sono","che","con","per","una","uno","gli","della","delle","dello","dell","come","non","alla","del","dei","le","il","lo"];
 STOP.iter().any(|stop|word.eq_ignore_ascii_case(stop))
}
fn sentence_lengths(text:&str)->Vec<usize>{
 let mut lengths=Vec::new();let mut count=0usize;
 for word in tokens(text){count+=1;if matches!(word.chars().last(),Some('.'|'!'|'?')){lengths.push(count);count=0;}}
 if count>0{lengths.push(count);}lengths
}
/// Computes bounded word-frequency and document-structure statistics.
pub fn analyze(text:&str)->Result<DocumentInsights,InsightsError>{
 if text.len()>MAX_DOCUMENT_BYTES{return Err(InsightsError::DocumentTooLarge);}
 let mut frequencies=BTreeMap::<String,usize>::new();let mut words=0usize;
 for word in tokens(text){
  words+=1;if words>MAX_WORDS{return Err(InsightsError::TooManyWords);}
  if word.chars().count()<3||stop_word(word){continue;}
  let normalized=word.chars().flat_map(char::to_lowercase).collect::<String>();
  *frequencies.entry(normalized).or_default()+=1;
 }
 let lengths=sentence_lengths(text);let sentences=lengths.len();
 let average=if sentences==0{0.0}else{words as f64/sentences as f64};
 let mut top_words=frequencies.into_iter().collect::<Vec<_>>();
 top_words.sort_by(|a,b|b.1.cmp(&a.1).then_with(||a.0.cmp(&b.0)));top_words.truncate(MAX_KEYWORDS);
 let paragraphs=text.split("\n\n").filter(|p|!p.trim().is_empty()).count();
 let reading_minutes=words.div_ceil(200);let speaking_minutes=words.div_ceil(130);
 Ok(DocumentInsights{
  characters:text.chars().count(),characters_without_whitespace:text.chars().filter(|c|!c.is_whitespace()).count(),
  words,unique_words:top_words.len(),paragraphs,sentences,average_words_per_sentence:average,
  longest_sentence_words:lengths.into_iter().max().unwrap_or(0),reading_minutes,speaking_minutes,top_words,
  heading_count:text.lines().filter(|line|{let line=line.trim_start();line.starts_with("# ")||line.starts_with("## ")||line.starts_with("### ")}).count(),
  list_item_count:text.lines().filter(|line|{let line=line.trim_start();line.starts_with("- ")||line.starts_with("* ")||line.starts_with("+ ")||line.starts_with("1. ")}).count(),
  link_count:text.matches("](").count(),
 })
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn counts_unicode_and_structure(){let i=analyze("# StrudelOffice\n\nRust macht Rust schnell.\n- Offline\n[Docs](https://example.test)").unwrap();assert_eq!(i.heading_count,1);assert_eq!(i.list_item_count,1);assert_eq!(i.link_count,1);assert!(i.characters>0);assert!(i.characters_without_whitespace<i.characters);}
 #[test]fn stop_words_are_excluded_from_keyword_frequency(){let i=analyze("the engine and the engine works").unwrap();assert_eq!(i.top_words,vec![("engine".into(),2),("works".into(),1)]);}
 #[test]fn reading_and_speaking_estimates_are_rounded_up(){let text=std::iter::repeat("word").take(260).collect::<Vec<_>>().join(" ");let i=analyze(&text).unwrap();assert_eq!(i.reading_minutes,2);assert_eq!(i.speaking_minutes,2);}
 #[test]fn empty_document_is_well_defined(){let i=analyze("").unwrap();assert_eq!(i.words,0);assert_eq!(i.average_words_per_sentence,0.0);assert_eq!(i.paragraphs,0);}
 #[test]fn document_limit_is_enforced(){assert_eq!(analyze(&"x".repeat(MAX_DOCUMENT_BYTES+1)),Err(InsightsError::DocumentTooLarge));}
}
