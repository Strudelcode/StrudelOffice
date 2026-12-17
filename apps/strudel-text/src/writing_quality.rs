//! Offline, deterministic writing-quality diagnostics for StrudelText.
//! This module does not rewrite user content;
 it reports bounded, anchored findings
//! so the editor can present them as review suggestions without changing the document.
use std::ops::Range;


pub const MAX_ANALYSIS_BYTES: usize = 2 * 1024 * 1024;

pub const MAX_FINDINGS: usize = 10_000;

pub const MAX_SENTENCE_CHARS: usize = 4_000;


#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub enum FindingKind { RepeatedWord, LongSentence, MissingTerminalPunctuation, MultipleSpaces, LeadingOrTrailingSpace, HeadingPunctuation, EmptyHeading, PassiveVoiceHint, RepeatedPunctuation, InconsistentEllipsis }
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum Severity { Info, Suggestion, Warning }
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct Finding { pub kind:FindingKind,pub severity:Severity,pub range:Range<usize>,pub message:String,pub suggestion:Option<String> }
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct AnalysisOptions { pub long_sentence_words:usize,pub check_passive_voice:bool,pub check_headings:bool,pub check_repeated_words:bool,pub check_spacing:bool }
impl Default for AnalysisOptions { fn default()->Self{Self{long_sentence_words:35,check_passive_voice:true,check_headings:true,check_repeated_words:true,check_spacing:true}} }
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum AnalysisError { DocumentTooLarge, InvalidThreshold }
impl std::fmt::Display for AnalysisError { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::DocumentTooLarge=>"document exceeds the 2 MiB analysis limit",Self::InvalidThreshold=>"sentence threshold must be between 5 and 200 words"})} }
impl std::error::Error for AnalysisError {}

fn push(out:&mut Vec<Finding>,finding:Finding){if out.len()<MAX_FINDINGS{out.push(finding);
}}
fn word_ranges(text:&str,base:usize)->Vec<(Range<usize>,&str)>{
    let mut result=Vec::new();
let mut start=None;

    for (i,ch) in text.char_indices(){
        if ch.is_alphanumeric()||ch=='\''||ch=='’'{if start.is_none(){start=Some(i);
}}
        else if let Some(s)=start.take(){result.push((base+s..base+i,&text[s..i]));
}
    }
    if let Some(s)=start{result.push((base+s..base+text.len(),&text[s..]));
}result
}
fn analyze_sentence(text:&str,offset:usize,limit:usize,out:&mut Vec<Finding>){
    let trimmed=text.trim();
if trimmed.is_empty(){return;
}
    if text.len()>MAX_SENTENCE_CHARS {
        push(out,Finding{kind:FindingKind::LongSentence,severity:Severity.Warning,range:offset..offset+text.len(),message:"Sentence exceeds the 4,000-byte analysis window;
 consider splitting it.".into(),suggestion:None});

        return;

    }
    let words=word_ranges(trimmed,offset+(text.len()-text.trim_start().len()));

    if words.len()>limit{
        push(out,Finding{kind:FindingKind::LongSentence,severity:Severity.Suggestion,range:offset..offset+text.len(),message:format!("This sentence contains {} words;
 consider splitting it.",words.len()),suggestion:None});

    }
    let last=trimmed.chars().last().unwrap_or(' ');

    if !matches!(last,'.'|'!'|'?'|':'|';
'|')'|']'|'\"'|'”'|'’'){
        push(out,Finding{kind:FindingKind::MissingTerminalPunctuation,severity:Severity.Info,range:offset..offset+text.len(),message:"Sentence may be missing terminal punctuation.".into(),suggestion:Some(format!("{trimmed}."))});

    }
}
/// Analyze plain text with UTF-8 byte ranges suitable for editor selections.
pub fn analyze(text:&str,options:AnalysisOptions)->Result<Vec<Finding>,AnalysisError>{
    if text.len()>MAX_ANALYSIS_BYTES{return Err(AnalysisError::DocumentTooLarge);
}
    if !(5..=200).contains(&options.long_sentence_words){return Err(AnalysisError::InvalidThreshold);
}
    let mut findings=Vec::new();

    let mut paragraph_offset=0usize;

    for paragraph in text.split_inclusive('\n'){
        let content=paragraph.strip_suffix('\n').unwrap_or(paragraph);

        if options.check_spacing{
            if content.starts_with(' ')||content.starts_with('\t'){
                push(&mut findings,Finding{kind:FindingKind::LeadingOrTrailingSpace,severity:Severity.Info,range:paragraph_offset..paragraph_offset+content.len(),message:"Paragraph starts with whitespace.".into(),suggestion:Some(content.trim_start().to_owned())});

            }
            if content.ends_with(' ')||content.ends_with('\t'){
                let end=paragraph_offset+content.trim_end().len();

                push(&mut findings,Finding{kind:FindingKind::LeadingOrTrailingSpace,severity:Severity.Info,range:end..paragraph_offset+content.len(),message:"Paragraph ends with whitespace.".into(),suggestion:None});

            }
            for (i,_) in content.match_indices("  "){
                push(&mut findings,Finding{kind:FindingKind::MultipleSpaces,severity:Severity.Info,range:paragraph_offset+i..paragraph_offset+i+2,message:"Multiple consecutive spaces.".into(),suggestion:Some(" ".into())});

            }
            for (i,_) in content.match_indices("!!").chain(content.match_indices("??")).chain(content.match_indices(",,")).chain(content.match_indices("..")){
                push(&mut findings,Finding{kind:FindingKind::RepeatedPunctuation,severity:Severity.Suggestion,range:paragraph_offset+i..paragraph_offset+i+2,message:"Repeated punctuation mark.".into(),suggestion:None});

            }
        }
        let trimmed=content.trim_start();

        if options.check_headings && (trimmed.starts_with("# ")||trimmed.starts_with("## ")||trimmed.starts_with("### ")){
            let heading=trimmed.trim_start_matches('#').trim();

            let start=paragraph_offset+(content.len()-trimmed.len());

            if heading.is_empty(){push(&mut findings,Finding{kind:FindingKind::EmptyHeading,severity:Severity.Warning,range:start..paragraph_offset+content.len(),message:"Heading has no text.".into(),suggestion:None});
}
            else if heading.ends_with('.')||heading.ends_with('!')||heading.ends_with('?'){
                push(&mut findings,Finding{kind:FindingKind::HeadingPunctuation,severity:Severity.Info,range:start..paragraph_offset+content.len(),message:"Headings usually do not need terminal punctuation.".into(),suggestion:Some(heading.trim_end_matches(|character| matches!(character, '.'|'!'|'?')).to_owned())});

            }
        }
        let mut sentence_start=0usize;

        for (i,ch) in content.char_indices(){
            if matches!(ch,'.'|'!'|'?'){
                let end=i+ch.len_utf8();
analyze_sentence(&content[sentence_start..end],paragraph_offset+sentence_start,options.long_sentence_words,&mut findings);
sentence_start=end;

            }
        }
        if sentence_start<content.len(){analyze_sentence(&content[sentence_start..],paragraph_offset+sentence_start,options.long_sentence_words,&mut findings);
}
        if options.check_repeated_words{
            let words=word_ranges(content,paragraph_offset);

            for pair in words.windows(2){
                if pair[0].1.eq_ignore_ascii_case(pair[1].1)&&pair[0].1.chars().any(char::is_alphabetic){
                    push(&mut findings,Finding{kind:FindingKind::RepeatedWord,severity:Severity.Warning,range:pair[0].0.start..pair[1].0.end,message:format!("The word '{}' appears twice in a row.",pair[0].1),suggestion:Some(pair[0].1.to_owned())});

                }
            }
        }
        if options.check_passive_voice{
            const AUX:&[&str]=&["was","were","is","are","been","being","wurde","wurden","ist","sind","è","sono","era","erano"];

            const PARTICIPLE:&[&str]=&["written","made","built","created","shown","used","done","found","written","geschrieben","gemacht","gebaut","erstellt","gezeigt","verwendet"];

            let words=word_ranges(content,paragraph_offset);

            for pair in words.windows(2){
                if AUX.iter().any(|a|pair[0].1.eq_ignore_ascii_case(a))&&PARTICIPLE.iter().any(|p|pair[1].1.eq_ignore_ascii_case(p)){
                    push(&mut findings,Finding{kind:FindingKind::PassiveVoiceHint,severity:Severity.Info,range:pair[0].0.start..pair[1].0.end,message:"Possible passive construction;
 consider whether an active sentence is clearer.".into(),suggestion:None});

                }
            }
        }
        paragraph_offset+=paragraph.len();

    }
    findings.sort_by_key(|f|(f.range.start,f.kind));
findings.truncate(MAX_FINDINGS);
Ok(findings)
}

#[cfg(test)]
mod tests{
 use super::*;

 #[test]fn repeated_words_have_exact_utf8_ranges(){let f=analyze("Das ist ist gut.",AnalysisOptions::default()).unwrap();
let x=f.iter().find(|x|x.kind==FindingKind::RepeatedWord).unwrap();
assert_eq!(&"Das ist ist gut."[x.range.clone()],"ist ist");
}
 #[test]fn paragraph_spacing_is_reported_without_mutation(){let s="  Hallo  Welt  \n";
let f=analyze(s,AnalysisOptions::default()).unwrap();
assert!(f.iter().any(|x|x.kind==FindingKind::MultipleSpaces));
assert!(f.iter().any(|x|x.kind==FindingKind::LeadingOrTrailingSpace));
assert_eq!(s,"  Hallo  Welt  \n");
}
 #[test]fn headings_and_passive_voice_are_hints(){let f=analyze("# Titel.\nThe report was written yesterday.",AnalysisOptions::default()).unwrap();
assert!(f.iter().any(|x|x.kind==FindingKind::HeadingPunctuation));
assert!(f.iter().any(|x|x.kind==FindingKind::PassiveVoiceHint));
}
 #[test]fn long_sentence_threshold_is_configurable(){let mut o=AnalysisOptions::default();
o.long_sentence_words=5;
let f=analyze("This sentence has six ordinary words.",o).unwrap();
assert!(f.iter().any(|x|x.kind==FindingKind::LongSentence));
}
 #[test]fn malformed_threshold_and_oversized_input_are_rejected(){let mut o=AnalysisOptions::default();
o.long_sentence_words=2;
assert_eq!(analyze("hello",o),Err(AnalysisError::InvalidThreshold));
assert_eq!(analyze(&"x".repeat(MAX_ANALYSIS_BYTES+1),AnalysisOptions::default()),Err(AnalysisError::DocumentTooLarge));
}
}
