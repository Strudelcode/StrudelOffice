//! Document accessibility checks and WCAG contrast calculations.
use crate::document::Document;
use crate::outline::{DocumentOutline,HeadingLevel};
use crate::rich_text::RichTextDocument;
pub const MAX_ACCESSIBILITY_ISSUES:usize=10_000;
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub enum IssueSeverity{Info,Warning,Error}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum AccessibilityCategory{Structure,Metadata,Contrast,Readability,Language}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct AccessibilityIssue{
    pub code:String,
    pub severity:IssueSeverity,
    pub category:AccessibilityCategory,
    pub message:String,
    pub suggestion:String,
    pub byte_offset:Option<usize>,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct DocumentMetadata{
    pub language:String,
    pub author:String,
    pub subject:String,
    pub title:String,
}
impl Default for DocumentMetadata{
    fn default()->Self{Self{language:"en".into(),author:String::new(),subject:String::new(),title:String::new()}}
}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct AccessibilityReport{
    pub issues:Vec<AccessibilityIssue>,
    pub score:u8,
}
impl AccessibilityReport{
    pub fn errors(&self)->usize{self.issues.iter().filter(|issue|issue.severity==IssueSeverity::Error).count()}
    pub fn warnings(&self)->usize{self.issues.iter().filter(|issue|issue.severity==IssueSeverity::Warning).count()}
    pub fn is_clean(&self)->bool{self.issues.is_empty()}
    fn add(&mut self,issue:AccessibilityIssue){
        if self.issues.len()<MAX_ACCESSIBILITY_ISSUES{self.issues.push(issue);}
    }
}
fn issue(code:&str,severity:IssueSeverity,category:AccessibilityCategory,message:&str,suggestion:&str,offset:Option<usize>)->AccessibilityIssue{
    AccessibilityIssue{code:code.into(),severity,category,message:message.into(),suggestion:suggestion.into(),byte_offset:offset}
}
fn parse_color(value:&str)->Option<[f64;3]>{
    if value.len()!=7||!value.starts_with('#'){return None;}
    let red=u8::from_str_radix(&value[1..3],16).ok()? as f64/255.0;
    let green=u8::from_str_radix(&value[3..5],16).ok()? as f64/255.0;
    let blue=u8::from_str_radix(&value[5..7],16).ok()? as f64/255.0;
    Some([red,green,blue])
}
fn linearize(channel:f64)->f64{
    if channel<=0.04045{channel/12.92}else{((channel+0.055)/1.055).powf(2.4)}
}
pub fn contrast_ratio(foreground:&str,background:&str)->Option<f64>{
    let fg=parse_color(foreground)?;let bg=parse_color(background)?;
    let luminance=|color:[f64;3]|0.2126*linearize(color[0])+0.7152*linearize(color[1])+0.0722*linearize(color[2]);
    let first=luminance(fg);let second=luminance(bg);
    Some((first.max(second)+0.05)/(first.min(second)+0.05))
}
pub fn audit_document(
    document:&Document,
    outline:&DocumentOutline,
    metadata:&DocumentMetadata,
    rich_text:Option<&RichTextDocument>,
)->AccessibilityReport{
    let mut report=AccessibilityReport::default();
    if document.title.trim().is_empty()||metadata.title.trim().is_empty(){
        report.add(issue("metadata.title",IssueSeverity::Warning,AccessibilityCategory::Metadata,
            "The document has no descriptive title.","Add a short title that identifies the document.",None));
    }
    if document.body.trim().is_empty(){
        report.add(issue("content.empty",IssueSeverity::Info,AccessibilityCategory::Readability,
            "The document contains no body text.","Add content or remove the empty document.",None));
    }
    if !valid_language(&metadata.language){
        report.add(issue("metadata.language",IssueSeverity::Error,AccessibilityCategory::Language,
            "The document language tag is invalid.","Use a BCP 47 language tag such as en, de or it.",None));
    }
    let mut previous=0u8;
    for heading in &outline.headings{
        let level=heading.level.number();
        if previous>0&&level>previous+1{
            report.add(issue("structure.heading.skip",IssueSeverity::Warning,AccessibilityCategory::Structure,
                "Heading levels skip one or more levels.","Use the next logical heading level to preserve navigation hierarchy.",Some(heading.range.start)));
        }
        previous=level;
    }
    if outline.headings.is_empty()&&document.body.lines().count()>20{
        report.add(issue("structure.no_headings",IssueSeverity::Warning,AccessibilityCategory::Structure,
            "A long document has no detected headings.","Add semantic headings so screen-reader users can navigate sections.",None));
    }
    for(index,paragraph)in document.body.split_inclusive('\n').enumerate(){
        let text=paragraph.trim();
        if text.chars().count()>1_000{
            let offset=document.body.split_inclusive('\n').take(index).map(str::len).sum();
            report.add(issue("readability.long_paragraph",IssueSeverity::Info,AccessibilityCategory::Readability,
                "A paragraph is unusually long.","Consider splitting the paragraph into smaller sections.",Some(offset)));
        }
    }
    if let Some(rich)=rich_text{
        for span in &rich.character_spans{
            if let Some(foreground)=span.style.foreground.as_deref(){
                if contrast_ratio(foreground,"#FFFFFF").is_some_and(|ratio|ratio<4.5){
                    report.add(issue("contrast.text",IssueSeverity::Warning,AccessibilityCategory::Contrast,
                        "Text color may not meet the WCAG AA contrast ratio on a white page.","Choose a darker foreground color or validate against the actual background.",Some(span.range.start)));
                }
            }
        }
        for paragraph in &rich.paragraph_spans{
            if paragraph.style.background.is_some(){
                report.add(issue("contrast.paragraph_background",IssueSeverity::Info,AccessibilityCategory::Contrast,
                    "A paragraph uses a custom background color.","Check foreground contrast against the selected paragraph background.",None));
            }
        }
    }
    let penalty=report.issues.iter().map(|issue|match issue.severity{IssueSeverity::Error=>20,IssueSeverity::Warning=>8,IssueSeverity::Info=>2}).sum::<u32>();
    report.score=100u32.saturating_sub(penalty).min(100) as u8;
    report
}
fn valid_language(value:&str)->bool{
    if value.is_empty()||value.len()>35{return false;}
    let parts=value.split('-').collect::<Vec<_>>();
    !parts.is_empty()&&parts.iter().enumerate().all(|(index,part)|{
        !part.is_empty()&&part.len()<=8&&part.bytes().all(|byte|{
            if index==0{byte.is_ascii_alphabetic()}else{byte.is_ascii_alphanumeric()}
        })
    })
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::document::Document;
    use crate::outline::DocumentOutline;
    use crate::rich_text::{CharacterStyle,RichTextDocument,TextRange};
    #[test]fn calculates_wcag_contrast_for_black_and_white(){
        let ratio=contrast_ratio("#000000","#FFFFFF").unwrap();
        assert!((ratio-21.0).abs()<0.001);
    }
    #[test]fn rejects_invalid_color_values(){
        assert_eq!(contrast_ratio("red","#FFFFFF"),None);
    }
    #[test]fn accepts_common_language_tags(){
        assert!(valid_language("en"));assert!(valid_language("de-AT"));assert!(valid_language("it"));
        assert!(!valid_language(""));assert!(!valid_language("en--US"));
    }
    #[test]fn warns_when_long_document_has_no_headings(){
        let document=Document{body:"A paragraph\\n".repeat(30),..Document::default()};
        let report=audit_document(&document,&DocumentOutline::default(),&DocumentMetadata::default(),None);
        assert!(report.issues.iter().any(|issue|issue.code=="structure.no_headings"));
    }
    #[test]fn detects_heading_level_skips(){
        let document=Document{body:"# One\\n### Three\\n".into(),..Document::default()};
        let outline=DocumentOutline::from_markdown(&document.body).unwrap();
        let report=audit_document(&document,&outline,&DocumentMetadata::default(),None);
        assert!(report.issues.iter().any(|issue|issue.code=="structure.heading.skip"));
    }
    #[test]fn detects_low_contrast_text_spans(){
        let mut rich=RichTextDocument::new("low contrast").unwrap();
        rich.apply_character_style(TextRange{start:0,end:12},CharacterStyle{foreground:Some("#AAAAAA".into()),..CharacterStyle::default()}).unwrap();
        let report=audit_document(&Document::default(),&DocumentOutline::default(),&DocumentMetadata::default(),Some(&rich));
        assert!(report.issues.iter().any(|issue|issue.code=="contrast.text"));
    }
    #[test]fn clean_documents_receive_a_full_score(){
        let document=Document{title:"Accessible".into(),body:"# Heading\\nShort paragraph.".into(),..Document::default()};
        let outline=DocumentOutline::from_markdown(&document.body).unwrap();
        let metadata=DocumentMetadata{title:"Accessible".into(),language:"en".into(),..DocumentMetadata::default()};
        let report=audit_document(&document,&outline,&metadata,None);
        assert_eq!(report.score,100);
    }
    #[test]fn issue_score_decreases_with_severity(){
        let document=Document{body:"x".repeat(2000),..Document::default()};
        let report=audit_document(&document,&DocumentOutline::default(),&DocumentMetadata{language:"bad--tag".into(),..DocumentMetadata::default()},None);
        assert!(report.score<100);assert!(report.errors()>0);
    }
}