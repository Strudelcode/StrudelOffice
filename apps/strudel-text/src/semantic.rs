//! Semantic document analysis that avoids formatting or rendering work.
use std::collections::{BTreeMap, BTreeSet};
pub const MAX_PARAGRAPHS: usize = 500_000;
pub const MAX_DIAGNOSTICS: usize = 50_000;
pub const MAX_HEADING_DEPTH: u8 = 9;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParagraphKind { Body, Heading(u8), Quote, Code, ListItem, Caption, Footnote }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParagraphSpan { pub start: usize, pub end: usize, pub kind: ParagraphKind, pub style_id: Option<u32> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SemanticIssueCode { EmptyHeading, SkippedHeadingLevel, DuplicateHeading, LongParagraph, RepeatedWord, TrailingWhitespace, MixedListIndent, MissingCaption }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemanticIssue { pub code: SemanticIssueCode, pub start: usize, pub end: usize, pub message: String, pub suggestion: String }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineEntry { pub level: u8, pub title: String, pub start: usize, pub end: usize, pub parent: Option<usize>, pub children: Vec<usize> }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentStatistics { pub characters: usize, pub characters_without_spaces: usize, pub words: usize, pub sentences: usize, pub paragraphs: usize, pub headings: usize, pub list_items: usize, pub reading_minutes: u32, pub speaking_minutes: u32, pub longest_word: usize, pub average_word_length_milli: u32 }
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SemanticError { TooManyParagraphs, InvalidSpan, InvalidHeadingLevel, InvalidReadingSpeed }
pub fn validate_spans(text:&str,spans:&[ParagraphSpan])->Result<(),SemanticError>{
 if spans.len()>MAX_PARAGRAPHS{return Err(SemanticError::TooManyParagraphs)}
 let mut previous_end=0usize;
 for span in spans{
  if span.start>span.end||span.end>text.len()||!text.is_char_boundary(span.start)||!text.is_char_boundary(span.end)||span.start<previous_end{return Err(SemanticError::InvalidSpan)}
  if let ParagraphKind::Heading(level)=span.kind{if level==0||level>MAX_HEADING_DEPTH{return Err(SemanticError::InvalidHeadingLevel)}}
  previous_end=span.end;
 } Ok(())
}
pub fn build_outline(text:&str,spans:&[ParagraphSpan])->Result<Vec<OutlineEntry>,SemanticError>{
 validate_spans(text,spans)?;let mut outline:Vec<OutlineEntry>=Vec::new();let mut parents:Vec<usize>=Vec::new();
 for span in spans{let ParagraphKind::Heading(level)=span.kind else{continue};let title=text[span.start..span.end].trim().to_owned();if title.is_empty(){continue}
  while parents.last().is_some_and(|index|outline[*index].level>=level){parents.pop();}
  let parent=parents.last().copied();let index=outline.len();outline.push(OutlineEntry{level,title,start:span.start,end:span.end,parent,children:Vec::new()});
  if let Some(parent_index)=parent{outline[parent_index].children.push(index);}parents.push(index);
 }Ok(outline)
}
pub fn analyze(text:&str,spans:&[ParagraphSpan],max_words:usize)->Result<Vec<SemanticIssue>,SemanticError>{
 validate_spans(text,spans)?;let mut issues=Vec::new();let mut heading_names=BTreeMap::<String,usize>::new();let mut previous_level=0u8;let mut list_indents=BTreeSet::<usize>::new();
 for span in spans{let fragment=&text[span.start..span.end];match span.kind{
  ParagraphKind::Heading(level)=>{if fragment.trim().is_empty(){add_issue(&mut issues,SemanticIssueCode::EmptyHeading,span.start,span.end,"Heading is empty","Add a short, descriptive heading or change the paragraph style.");}
   if previous_level>0&&level>previous_level.saturating_add(1){add_issue(&mut issues,SemanticIssueCode::SkippedHeadingLevel,span.start,span.end,"Heading level skips a hierarchy level","Use the next heading level to preserve a navigable outline.");}
   previous_level=level;let key=fragment.trim().to_lowercase();if !key.is_empty()&&heading_names.insert(key,span.start).is_some(){add_issue(&mut issues,SemanticIssueCode::DuplicateHeading,span.start,span.end,"Heading text is repeated","Differentiate the heading or verify that the repeated section is intentional.");}}
  ParagraphKind::ListItem=>{list_indents.insert(fragment.chars().take_while(|c|c.is_whitespace()).count());}_=>{}}
  let words=fragment.split_whitespace().count();if words>max_words{add_issue(&mut issues,SemanticIssueCode::LongParagraph,span.start,span.end,"Paragraph exceeds the configured word count","Split the paragraph into smaller, focused units.");}
  if fragment.ends_with(' ')||fragment.ends_with('\t'){add_issue(&mut issues,SemanticIssueCode::TrailingWhitespace,span.end.saturating_sub(1),span.end,"Paragraph ends with whitespace","Remove trailing spaces to keep source text tidy.");}
  let tokens:Vec<&str>=fragment.split_whitespace().collect();for pair in tokens.windows(2){if pair[0].eq_ignore_ascii_case(pair[1])&&pair[0].len()>2{add_issue(&mut issues,SemanticIssueCode::RepeatedWord,span.start,span.end,"A word appears twice in succession","Review the repeated word.");break;}}
  if issues.len()>=MAX_DIAGNOSTICS{break;}
 }
 if list_indents.len()>1{add_issue(&mut issues,SemanticIssueCode::MixedListIndent,0,text.len(),"List paragraphs use inconsistent indentation","Normalize list indentation with the list formatting controls.");}Ok(issues)
}
fn add_issue(issues:&mut Vec<SemanticIssue>,code:SemanticIssueCode,start:usize,end:usize,message:&str,suggestion:&str){if issues.len()<MAX_DIAGNOSTICS{issues.push(SemanticIssue{code,start,end,message:message.to_owned(),suggestion:suggestion.to_owned()});}}
pub fn statistics(text:&str,spans:&[ParagraphSpan],reading_wpm:u32,speaking_wpm:u32)->Result<DocumentStatistics,SemanticError>{
 validate_spans(text,spans)?;if reading_wpm==0||speaking_wpm==0{return Err(SemanticError::InvalidReadingSpeed)}
 let words:Vec<&str>=text.split_whitespace().collect();let characters=text.chars().count();let non_space=text.chars().filter(|c|!c.is_whitespace()).count();let sentences=text.chars().filter(|c|matches!(c,'.'|'!'|'?'|'。'|'！'|'？')).count();
 let total_word_chars:usize=words.iter().map(|word|word.chars().count()).sum();let longest_word=words.iter().map(|word|word.chars().count()).max().unwrap_or(0);
 let headings=spans.iter().filter(|span|matches!(span.kind,ParagraphKind::Heading(_))).count();let list_items=spans.iter().filter(|span|span.kind==ParagraphKind::ListItem).count();let paragraphs=spans.len();
 let rounded=|speed:u32|->u32{((words.len() as u64*60+speed as u64-1)/speed as u64).min(u32::MAX as u64) as u32};
 Ok(DocumentStatistics{characters,characters_without_spaces:non_space,words:words.len(),sentences,paragraphs,headings,list_items,reading_minutes:rounded(reading_wpm),speaking_minutes:rounded(speaking_wpm),longest_word,average_word_length_milli:if words.is_empty(){0}else{((total_word_chars as u64*1000)/words.len() as u64) as u32}})
}
pub fn paragraph_at(spans:&[ParagraphSpan],offset:usize)->Option<usize>{spans.binary_search_by(|span|if offset<span.start{std::cmp::Ordering::Greater}else if offset>=span.end{std::cmp::Ordering::Less}else{std::cmp::Ordering::Equal}).ok()}
pub fn next_heading(outline:&[OutlineEntry],offset:usize,backwards:bool)->Option<&OutlineEntry>{if backwards{outline.iter().rev().find(|entry|entry.start<offset)}else{outline.iter().find(|entry|entry.start>offset)}}
pub fn heading_path(outline:&[OutlineEntry],index:usize)->Vec<String>{let mut path=Vec::new();let mut current=Some(index);while let Some(position)=current{let Some(entry)=outline.get(position)else{break};path.push(entry.title.clone());current=entry.parent;}path.reverse();path}
#[cfg(test)]mod tests{use super::*;fn spans(text:&str)->Vec<ParagraphSpan>{let first=text.find("Title").unwrap();let second=text.find("Body").unwrap();vec![ParagraphSpan{start:first,end:first+5,kind:ParagraphKind::Heading(1),style_id:None},ParagraphSpan{start:second,end:text.len(),kind:ParagraphKind::Body,style_id:None}]}
#[test]fn outline_parent_child(){let text="Title\nSubheading";let ranges=vec![ParagraphSpan{start:0,end:5,kind:ParagraphKind::Heading(1),style_id:None},ParagraphSpan{start:6,end:text.len(),kind:ParagraphKind::Heading(2),style_id:None}];let outline=build_outline(text,&ranges).unwrap();assert_eq!(outline[1].parent,Some(0));assert_eq!(heading_path(&outline,1),vec!["Title","Subheading"]);}
#[test]fn statistics_counts(){let text="Title\nBody text here.";let result=statistics(text,&spans(text),200,100).unwrap();assert_eq!(result.words,4);assert_eq!(result.sentences,1);assert_eq!(result.speaking_minutes,1);}
#[test]fn repeated_word_detected(){let text="Title\nthis is is repeated";let mut ranges=spans(text);ranges[1].start=6;let issues=analyze(text,&ranges,100).unwrap();assert!(issues.iter().any(|issue|issue.code==SemanticIssueCode::RepeatedWord));}
#[test]fn paragraph_lookup_boundaries(){let text="Title\nBody";let ranges=spans(text);assert_eq!(paragraph_at(&ranges,0),Some(0));assert_eq!(paragraph_at(&ranges,5),None);assert_eq!(paragraph_at(&ranges,6),Some(1));}
#[test]fn rejects_utf8_mid_character(){let text="ä";let invalid=vec![ParagraphSpan{start:1,end:2,kind:ParagraphKind::Body,style_id:None}];assert_eq!(validate_spans(text,&invalid),Err(SemanticError::InvalidSpan));}}
