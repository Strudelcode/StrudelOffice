//! Offline dictionary and spelling diagnostics with bounded edit-distance suggestions.
use std::collections::{BTreeSet,HashMap};
use std::ops::Range;
pub const MAX_DICTIONARY_WORDS:usize=500_000;
pub const MAX_WORD_BYTES:usize=64;
pub const MAX_SUGGESTIONS:usize=8;
pub const MAX_SPELL_ISSUES:usize=100_000;
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]pub enum SpellLocale{English,German,Italian}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum SpellIssueKind{UnknownWord,RepeatedWord,AllCaps,LongWord}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct SpellIssue{pub range:Range<usize>,pub word:String,pub kind:SpellIssueKind,pub suggestions:Vec<String>}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct SpellOptions{pub check_repeated:bool,pub check_all_caps:bool,pub max_word_length:usize,pub suggestions:bool}
impl Default for SpellOptions{fn default()->Self{Self{check_repeated:true,check_all_caps:false,max_word_length:40,suggestions:true}}}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum SpellError{WordTooLong,DictionaryFull,InvalidWord,TextTooLarge}
impl std::fmt::Display for SpellError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::WordTooLong=>"dictionary word exceeds the supported length",Self::DictionaryFull=>"dictionary has reached its entry limit",Self::InvalidWord=>"dictionary word is invalid",Self::TextTooLarge=>"spell-check input exceeds the supported size"})}}
impl std::error::Error for SpellError{}
fn normalize(word:&str)->String{word.trim_matches(|character:char|!character.is_alphanumeric()&&character!='\''&&character!='’').to_lowercase()}
fn word_char(character:char)->bool{character.is_alphanumeric()||character=='\''||character=='’'}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct SpellingDictionary{words:BTreeSet<String>,ignored:BTreeSet<String>,custom:BTreeSet<String>}
impl SpellingDictionary{
 pub fn len(&self)->usize{self.words.len()+self.custom.len()}
 pub fn is_empty(&self)->bool{self.words.is_empty()&&self.custom.is_empty()}
 pub fn contains(&self,word:&str)->bool{let word=normalize(word);self.words.contains(&word)||self.custom.contains(&word)||self.ignored.contains(&word)}
 pub fn add_word(&mut self,word:&str)->Result<(),SpellError>{let word=normalize(word);if word.is_empty()||word.len()>MAX_WORD_BYTES||!word.chars().all(word_char){return Err(SpellError::InvalidWord);}if self.len()>=MAX_DICTIONARY_WORDS&&!self.custom.contains(&word){return Err(SpellError::DictionaryFull);}self.custom.insert(word);Ok(())}
 pub fn remove_custom_word(&mut self,word:&str)->bool{self.custom.remove(&normalize(word))}
 pub fn ignore_word(&mut self,word:&str)->Result<(),SpellError>{let word=normalize(word);if word.is_empty()||word.len()>MAX_WORD_BYTES{return Err(SpellError::InvalidWord);}self.ignored.insert(word);Ok(())}
 pub fn import_word_list(&mut self,text:&str)->Result<usize,SpellError>{
  if text.len()>32*1024*1024{return Err(SpellError::TextTooLarge);}let mut prepared=BTreeSet::new();
  for line in text.lines(){let word=normalize(line);if word.is_empty(){continue;}if word.len()>MAX_WORD_BYTES{return Err(SpellError::WordTooLong);}if !word.chars().all(word_char){return Err(SpellError::InvalidWord);}prepared.insert(word);}
  if self.len().saturating_add(prepared.len())>MAX_DICTIONARY_WORDS{return Err(SpellError::DictionaryFull);}
  let before=self.words.len();self.words.extend(prepared);Ok(self.words.len()-before)
 }
 pub fn words(&self)->impl Iterator<Item=&str>{self.words.iter().chain(self.custom.iter()).map(String::as_str)}
 pub fn suggest(&self,word:&str)->Vec<String>{
  let target=normalize(word);if target.is_empty()||target.len()>MAX_WORD_BYTES{return Vec::new();}
  let mut candidates=self.words().filter_map(|candidate|{
   if candidate.chars().next()!=target.chars().next(){return None;}
   bounded_distance(&target,candidate,2).map(|distance|(distance,candidate.to_owned()))
  }).collect::<Vec<_>>();
  candidates.sort_by(|a,b|a.0.cmp(&b.0).then_with(||a.1.cmp(&b.1)));
  candidates.into_iter().take(MAX_SUGGESTIONS).map(|(_,word)|word).collect()
 }
}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct SpellChecker{pub dictionaries:HashMap<SpellLocale,SpellingDictionary>}
impl SpellChecker{
 pub fn dictionary_mut(&mut self,locale:SpellLocale)->&mut SpellingDictionary{self.dictionaries.entry(locale).or_default()}
 pub fn dictionary(&self,locale:SpellLocale)->Option<&SpellingDictionary>{self.dictionaries.get(&locale)}
 pub fn check(&self,text:&str,locale:SpellLocale,options:SpellOptions)->Result<Vec<SpellIssue>,SpellError>{
  if text.len()>25*1024*1024{return Err(SpellError::TextTooLarge);}
  let dictionary=self.dictionaries.get(&locale);let mut issues=Vec::new();let mut previous:Option<String>=None;let mut cursor=0usize;
  while cursor<text.len(){
   let character=text[cursor..].chars().next().unwrap();
   if !word_char(character){cursor+=character.len_utf8();continue;}
   let start=cursor;let mut end=cursor;
   for(offset,next)in text[start..].char_indices(){if !word_char(next){break;}end=start+offset+next.len_utf8();}
   let word=&text[start..end];let normalized=normalize(word);
   if options.check_repeated&&previous.as_ref().is_some_and(|last|last==&normalized)&&!normalized.is_empty(){
    issues.push(SpellIssue{range:start..end,word:word.into(),kind:SpellIssueKind::RepeatedWord,suggestions:Vec::new()});
   }else if options.check_all_caps&&word.chars().filter(|ch|ch.is_alphabetic()).count()>1&&word.chars().all(|ch|!ch.is_alphabetic()||ch.is_uppercase()){
    issues.push(SpellIssue{range:start..end,word:word.into(),kind:SpellIssueKind::AllCaps,suggestions:Vec::new()});
   }else if word.chars().count()>options.max_word_length{
    issues.push(SpellIssue{range:start..end,word:word.into(),kind:SpellIssueKind::LongWord,suggestions:Vec::new()});
   }else if !dictionary.is_some_and(|dictionary|dictionary.contains(&normalized)){
    let suggestions=if options.suggestions{dictionary.map_or_else(Vec::new,|dictionary|dictionary.suggest(word))}else{Vec::new()};
    issues.push(SpellIssue{range:start..end,word:word.into(),kind:SpellIssueKind::UnknownWord,suggestions});
   }
   previous=Some(normalized);cursor=end;if issues.len()>=MAX_SPELL_ISSUES{break;}
  }
  Ok(issues)
 }
}
fn bounded_distance(left:&str,right:&str,limit:usize)->Option<usize>{
 let a=left.chars().collect::<Vec<_>>();let b=right.chars().collect::<Vec<_>>();if a.len().abs_diff(b.len())>limit{return None;}
 let mut before_previous=vec![0usize;b.len()+1];let mut previous=(0..=b.len()).collect::<Vec<_>>();let mut current=vec![0usize;b.len()+1];
 for(i,a_char)in a.iter().enumerate(){current[0]=i+1;let mut minimum=current[0];
  for(j,b_char)in b.iter().enumerate(){let cost=usize::from(a_char!=b_char);current[j+1]=(previous[j+1]+1).min(current[j]+1).min(previous[j]+cost);
   if i>0&&j>0&&a_char==&b[j-1]&&a[i-1]==*b_char{current[j+1]=current[j+1].min(before_previous[j-1]+1);}minimum=minimum.min(current[j+1]);}
  if minimum>limit{return None;}before_previous.clone_from(&previous);previous.clone_from(&current);
 }
 (previous[b.len()]<=limit).then_some(previous[b.len()])
}
#[cfg(test)]mod tests{
 use super::*;
 fn checker()->SpellChecker{let mut c=SpellChecker::default();c.dictionary_mut(SpellLocale::English).import_word_list("hello\nworld\nstrudel\ntext\n").unwrap();c}
 #[test]fn imports_words_and_normalizes_case(){assert!(checker().dictionary(SpellLocale::English).unwrap().contains("HELLO"));}
 #[test]fn finds_unknown_words_with_utf8_byte_ranges(){let issues=checker().check("hello wurld",SpellLocale::English,SpellOptions::default()).unwrap();assert_eq!(issues.len(),1);assert_eq!(&"hello wurld"[issues[0].range.clone()],"wurld");}
 #[test]fn suggests_close_dictionary_words(){assert!(checker().dictionary(SpellLocale::English).unwrap().suggest("wurld").contains(&"world".into()));}
 #[test]fn custom_and_ignored_words_are_accepted(){let mut c=checker();let d=c.dictionary_mut(SpellLocale::English);d.add_word("wurld").unwrap();d.ignore_word("helo").unwrap();assert!(c.check("wurld helo",SpellLocale::English,SpellOptions::default()).unwrap().is_empty());}
 #[test]fn detects_repeated_words(){let issues=checker().check("hello hello world",SpellLocale::English,SpellOptions::default()).unwrap();assert!(issues.iter().any(|issue|issue.kind==SpellIssueKind::RepeatedWord));}
 #[test]fn detects_all_caps_when_enabled(){let options=SpellOptions{check_all_caps:true,..SpellOptions::default()};let issues=checker().check("HELLO world",SpellLocale::English,options).unwrap();assert!(issues.iter().any(|issue|issue.kind==SpellIssueKind::AllCaps));}
 #[test]fn detects_long_words(){let options=SpellOptions{max_word_length:5,..SpellOptions::default()};let issues=checker().check("extraordinary",SpellLocale::English,options).unwrap();assert_eq!(issues[0].kind,SpellIssueKind::LongWord);}
 #[test]fn supports_independent_locale_dictionaries(){let mut c=SpellChecker::default();c.dictionary_mut(SpellLocale::German).add_word("hallo").unwrap();assert!(c.check("hallo",SpellLocale::German,SpellOptions::default()).unwrap().is_empty());assert_eq!(c.check("hallo",SpellLocale::Italian,SpellOptions::default()).unwrap().len(),1);}
 #[test]fn rejects_invalid_dictionary_words(){let mut d=SpellingDictionary::default();assert_eq!(d.add_word(""),Err(SpellError::InvalidWord));assert_eq!(d.add_word(&"x".repeat(MAX_WORD_BYTES+1)),Err(SpellError::InvalidWord));}
 #[test]fn bounded_edit_distance_handles_transposition(){assert_eq!(bounded_distance("world","wrold",2),Some(1));}
}
