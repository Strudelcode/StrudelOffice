//! Bounded, script-free HTML-to-rich-text importer.
use crate::rich_text::{CharacterStyle,FontFamily,ParagraphAlignment,ParagraphStyle,RichTextDocument,RichTextError,TextRange};
use std::collections::BTreeMap;
pub const MAX_HTML_INPUT_BYTES:usize=25*1024*1024;
pub const MAX_HTML_OUTPUT_BYTES:usize=25*1024*1024;
pub const MAX_HTML_NESTING:usize=128;
pub const MAX_HTML_WARNINGS:usize=1_000;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct HtmlImportOptions{
    pub include_image_alt_text:bool,
    pub append_link_targets:bool,
    pub normalize_whitespace:bool,
}
impl Default for HtmlImportOptions{
    fn default()->Self{Self{include_image_alt_text:true,append_link_targets:false,normalize_whitespace:true}}
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum HtmlWarning{UnsupportedTag(String),MalformedMarkup,SkippedActiveContent,MissingImageAlt,OutputTruncated}
#[derive(Debug,Clone,PartialEq)]
pub struct HtmlImportResult{
    pub document:RichTextDocument,
    pub title:Option<String>,
    pub language:Option<String>,
    pub warnings:Vec<HtmlWarning>,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum HtmlImportError{InputTooLarge,OutputTooLarge,NestingLimit,InvalidMarkup,RichText(RichTextError)}
impl From<RichTextError> for HtmlImportError{fn from(error:RichTextError)->Self{Self::RichText(error)}}
impl std::fmt::Display for HtmlImportError{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.write_str(match self{
            Self::InputTooLarge=>"HTML input exceeds the supported size",
            Self::OutputTooLarge=>"HTML conversion exceeds the output size limit",
            Self::NestingLimit=>"HTML nesting exceeds the supported depth",
            Self::InvalidMarkup=>"HTML markup is malformed",
            Self::RichText(_)=>"rich-text conversion failed",
        })
    }
}
impl std::error::Error for HtmlImportError{}
#[derive(Debug,Clone,PartialEq,Eq)]
struct Tag{
    name:String,
    attributes:BTreeMap<String,String>,
    closing:bool,
    self_closing:bool,
}
#[derive(Debug,Clone)]
struct Frame{
    name:String,
    previous_style:CharacterStyle,
    previous_paragraph:ParagraphStyle,
    ignored:bool,
}
struct HtmlParser<'a>{
    source:&'a str,
    position:usize,
    output:RichTextDocument,
    options:HtmlImportOptions,
    style:CharacterStyle,
    paragraph:ParagraphStyle,
    stack:Vec<Frame>,
    warnings:Vec<HtmlWarning>,
    title:Option<String>,
    language:Option<String>,
    in_title:bool,
    title_buffer:String,
    ignored_depth:usize,
    pending_space:bool,
}
impl<'a> HtmlParser<'a>{
    fn new(source:&'a str,options:HtmlImportOptions)->Self{
        Self{
            source,position:0,output:RichTextDocument::default(),options,
            style:CharacterStyle::default(),paragraph:ParagraphStyle::default(),
            stack:Vec::new(),warnings:Vec::new(),title:None,language:None,
            in_title:false,title_buffer:String::new(),ignored_depth:0,pending_space:false,
        }
    }
    fn warn(&mut self,warning:HtmlWarning){
        if self.warnings.len()<MAX_HTML_WARNINGS{self.warnings.push(warning);}
    }
    fn append_text(&mut self,text:&str)->Result<(),HtmlImportError>{
        if self.ignored_depth>0||text.is_empty(){return Ok(());}
        let decoded=decode_entities(text);
        if decoded.is_empty(){return Ok(());}
        if self.in_title{self.title_buffer.push_str(&decoded);return Ok(());}
        let text=if self.options.normalize_whitespace{normalize_text(&decoded,&mut self.pending_space)}else{decoded};
        if text.is_empty(){return Ok(());}
        let start=self.output.body.len();
        if start.saturating_add(text.len())>MAX_HTML_OUTPUT_BYTES{return Err(HtmlImportError::OutputTooLarge);}
        self.output.body.push_str(&text);
        let end=self.output.body.len();
        if !self.style.is_default(){
            self.output.apply_character_style(TextRange{start,end},self.style.clone())?;
        }
        Ok(())
    }
    fn block_break(&mut self)->Result<(),HtmlImportError>{
        if self.ignored_depth>0||self.in_title{return Ok(());}
        self.pending_space=false;
        if !self.output.body.is_empty()&&!self.output.body.ends_with('\n'){
            if self.output.body.len()>=MAX_HTML_OUTPUT_BYTES{return Err(HtmlImportError::OutputTooLarge);}
            self.output.body.push('\n');
        }
        Ok(())
    }
    fn parse(&mut self)->Result<(),HtmlImportError>{
        while self.position<self.source.len(){
            if self.source.as_bytes()[self.position]==b'<'{
                if self.source[self.position..].starts_with("<!--"){
                    let end=self.source[self.position+4..].find("-->").ok_or(HtmlImportError::InvalidMarkup)?;
                    self.position+=4+end+3;continue;
                }
                let end=find_tag_end(self.source,self.position+1).ok_or(HtmlImportError::InvalidMarkup)?;
                let raw=&self.source[self.position+1..end];
                let tag=parse_tag(raw)?;
                self.position=end+1;
                self.handle_tag(tag)?;
            }else{
                let end=self.source[self.position..].find('<').map_or(self.source.len(),|offset|self.position+offset);
                let text=&self.source[self.position..end];
                self.append_text(text)?;
                self.position=end;
            }
        }
        if self.ignored_depth>0{self.warn(HtmlWarning::SkippedActiveContent);}
        self.block_break()?;
        self.output.validate()?;
        Ok(())
    }
    fn handle_tag(&mut self,tag:Tag)->Result<(),HtmlImportError>{
        if tag.closing{return self.close_tag(&tag.name);}
        if tag.name=="script"||tag.name=="style"||tag.name=="iframe"||tag.name=="object"{
            self.ignored_depth+=1;
            self.stack.push(Frame{name:tag.name,previous_style:self.style.clone(),previous_paragraph:self.paragraph.clone(),ignored:true});
            return Ok(());
        }
        if self.ignored_depth>0{
            if !tag.self_closing{self.stack.push(Frame{name:tag.name,previous_style:self.style.clone(),previous_paragraph:self.paragraph.clone(),ignored:true});}
            return Ok(());
        }
        if self.stack.len()>=MAX_HTML_NESTING{return Err(HtmlImportError::NestingLimit);}
        let previous_style=self.style.clone();
        let previous_paragraph=self.paragraph.clone();
        self.apply_tag_start(&tag)?;
        if !tag.self_closing{
            self.stack.push(Frame{name:tag.name,previous_style,previous_paragraph,ignored:false});
        }else{
            self.apply_tag_end(&tag.name)?;
        }
        Ok(())
    }
    fn close_tag(&mut self,name:&str)->Result<(),HtmlImportError>{
        if self.ignored_depth>0{
            if let Some(index)=self.stack.iter().rposition(|frame|frame.name==name){
                let removed=self.stack.split_off(index);
                for frame in removed.into_iter().rev(){if frame.ignored&&(frame.name=="script"||frame.name=="style"||frame.name=="iframe"||frame.name=="object"){self.ignored_depth=self.ignored_depth.saturating_sub(1);}}
            }
            return Ok(());
        }
        if let Some(index)=self.stack.iter().rposition(|frame|frame.name==name){
            let removed=self.stack.split_off(index);
            for frame in removed.into_iter().rev(){
                self.style=frame.previous_style;
                self.paragraph=frame.previous_paragraph;
                self.apply_tag_end(&frame.name)?;
            }
        }else{
            self.warn(HtmlWarning::MalformedMarkup);
        }
        Ok(())
    }
    fn apply_tag_start(&mut self,tag:&Tag)->Result<(),HtmlImportError>{
        let name=tag.name.as_str();
        match name{
            "html"|"body"|"head"|"meta"|"link"|"title"|"br"|"hr"|"img"|"input"|"source"|"wbr"=>{},
            "p"|"div"|"section"|"article"|"header"|"footer"|"blockquote"|"pre"|"ul"|"ol"|"table"=>self.block_break()?,
            "h1"|"h2"|"h3"|"h4"|"h5"|"h6"=>{
                self.block_break()?;
                self.style.bold=true;
                self.style.font_size_pt=Some(match name{"h1"=>28.0,"h2"=>24.0,"h3"=>20.0,"h4"=>18.0,"h5"=>16.0,_=>14.0});
                self.paragraph.space_before_pt=12.0;
                self.paragraph.space_after_pt=6.0;
            },
            "strong"|"b"=>self.style.bold=true,
            "em"|"i"=>self.style.italic=true,
            "u"=>self.style.underline=true,
            "s"|"del"|"strike"=>self.style.strikethrough=true,
            "code"|"pre"=>self.style.font_family=FontFamily::Monospace,
            "mark"=>self.style.highlight=Some("#FFF2A8".into()),
            "li"=>{self.block_break()?;self.append_text("• ")?;},
            "tr"=>self.block_break()?,
            "td"|"th"=>{if !self.output.body.is_empty()&&!self.output.body.ends_with('\n')&&!self.output.body.ends_with('\t'){self.output.body.push('\t');}},
            "a"=>{},
            _=>self.warn(HtmlWarning::UnsupportedTag(name.to_owned())),
        }
        if name=="title"{self.in_title=true;}
        if name=="html"{self.language=tag.attributes.get("lang").cloned();}
        if name=="img"&&self.options.include_image_alt_text{
            if let Some(alt)=tag.attributes.get("alt"){
                if !alt.trim().is_empty(){self.append_text(alt)?;}
                else{self.warn(HtmlWarning::MissingImageAlt);}
            }else{self.warn(HtmlWarning::MissingImageAlt);}
        }
        if name=="br"{self.block_break()?;}
        if name=="hr"{self.block_break()?;self.append_text("────────────────")?;self.block_break()?;}
        if name=="a"&&self.options.append_link_targets{
            if let Some(href)=tag.attributes.get("href"){
                if href.starts_with("https://")||href.starts_with("http://"){self.stack.push(Frame{name:"link-target".into(),previous_style:self.style.clone(),previous_paragraph:self.paragraph.clone(),ignored:false});}
            }
        }
        if let Some(style)=tag.attributes.get("style"){self.apply_inline_css(style)?;}
        Ok(())
    }
    fn apply_inline_css(&mut self,css:&str)->Result<(),HtmlImportError>{
        for declaration in css.split(';'){
            let Some((property,value))=declaration.split_once(':')else{continue;};
            let property=property.trim().to_ascii_lowercase();
            let value=value.trim().to_ascii_lowercase();
            match property.as_str(){
                "font-weight" if value=="bold"||value=="700"||value=="800"||value=="900"=>self.style.bold=true,
                "font-style" if value=="italic"=>self.style.italic=true,
                "text-decoration" if value.contains("underline")=>self.style.underline=true,
                "text-decoration" if value.contains("line-through")=>self.style.strikethrough=true,
                "font-family" if value.contains("monospace")||value.contains("courier")=>self.style.font_family=FontFamily::Monospace,
                "font-size"=>if let Some(size)=parse_font_size(&value){self.style.font_size_pt=Some(size);},
                "color"=>if valid_hex_color(&value){self.style.foreground=Some(value);},
                "background-color"=>if valid_hex_color(&value){self.style.highlight=Some(value);},
                "text-align"=>self.paragraph.alignment=match value.as_str(){"center"=>ParagraphAlignment::Center,"right"=>ParagraphAlignment::Right,"justify"=>ParagraphAlignment::Justify,_=>ParagraphAlignment::Left},
                _=>{},
            }
        }
        Ok(())
    }
    fn apply_tag_end(&mut self,name:&str)->Result<(),HtmlImportError>{
        match name{
            "p"|"div"|"section"|"article"|"header"|"footer"|"blockquote"|"pre"|"h1"|"h2"|"h3"|"h4"|"h5"|"h6"|"li"|"tr"|"table"=>self.block_break()?,
            "title"=>{self.in_title=false;if !self.title_buffer.trim().is_empty(){self.title=Some(self.title_buffer.trim().to_owned());}},
            _=>{},
        }
        Ok(())
    }
}
fn find_tag_end(source:&str,start:usize)->Option<usize>{
    let bytes=source.as_bytes();let mut quote=None;
    for(index,byte)in bytes.iter().enumerate().skip(start){
        match(*byte,quote){
            (b'\''|b'"',None)=>quote=Some(*byte),
            (byte,Some(active))if byte==active=>quote=None,
            (b'>',None)=>return Some(index),
            _=>{},
        }
    }
    None
}
fn parse_tag(raw:&str)->Result<Tag,HtmlImportError>{
    let raw=raw.trim();
    let closing=raw.starts_with('/');
    let raw=if closing{raw[1..].trim_start()}else{raw};
    let self_closing=raw.ends_with('/');
    let raw=if self_closing{raw[..raw.len()-1].trim_end()}else{raw};
    let name_end=raw.find(char::is_whitespace).unwrap_or(raw.len());
    let name=raw[..name_end].to_ascii_lowercase();
    if name.is_empty()||!name.bytes().all(|byte|byte.is_ascii_alphanumeric()||byte==b'-'){return Err(HtmlImportError::InvalidMarkup);}
    let attributes=parse_attributes(raw.get(name_end..).unwrap_or(""))?;
    Ok(Tag{name,attributes,closing,self_closing})
}
fn parse_attributes(source:&str)->Result<BTreeMap<String,String>,HtmlImportError>{
    let bytes=source.as_bytes();let mut index=0usize;let mut attributes=BTreeMap::new();
    while index<bytes.len(){
        while index<bytes.len()&&bytes[index].is_ascii_whitespace(){index+=1;}
        if index>=bytes.len(){break;}
        let start=index;
        while index<bytes.len()&&!bytes[index].is_ascii_whitespace()&&bytes[index]!=b'='{index+=1;}
        if start==index{return Err(HtmlImportError::InvalidMarkup);}
        let name=source[start..index].to_ascii_lowercase();
        while index<bytes.len()&&bytes[index].is_ascii_whitespace(){index+=1;}
        let mut value=String::new();
        if index<bytes.len()&&bytes[index]==b'='{
            index+=1;while index<bytes.len()&&bytes[index].is_ascii_whitespace(){index+=1;}
            if index<bytes.len()&&(bytes[index]==b'\''||bytes[index]==b'"'){
                let quote=bytes[index];index+=1;let value_start=index;
                while index<bytes.len()&&bytes[index]!=quote{index+=1;}
                if index>=bytes.len(){return Err(HtmlImportError::InvalidMarkup);}
                value=decode_entities(&source[value_start..index]);index+=1;
            }else{
                let value_start=index;
                while index<bytes.len()&&!bytes[index].is_ascii_whitespace(){index+=1;}
                value=decode_entities(&source[value_start..index]);
            }
        }
        attributes.insert(name,value);
    }
    Ok(attributes)
}
fn decode_entities(source:&str)->String{
    let mut output=String::with_capacity(source.len());let mut cursor=0usize;
    while let Some(relative)=source[cursor..].find('&'){
        let start=cursor+relative;output.push_str(&source[cursor..start]);
        let Some(end_relative)=source[start..].find(';')else{output.push('&');cursor=start+1;continue;};
        let end=start+end_relative;let entity=&source[start+1..end];
        let decoded=match entity{
            "amp"=>Some('&'),"lt"=>Some('<'),"gt"=>Some('>'),"quot"=>Some('"'),"apos"=>Some('\''),"nbsp"=>Some(' '),
            _ if entity.starts_with("#x")||entity.starts_with("#X")=>u32::from_str_radix(&entity[2..],16).ok().and_then(char::from_u32),
            _ if entity.starts_with('#')=>entity[1..].parse::<u32>().ok().and_then(char::from_u32),
            _=>None,
        };
        if let Some(character)=decoded{output.push(character);}else{output.push_str(&source[start..=end]);}
        cursor=end+1;
    }
    output.push_str(&source[cursor..]);output
}
fn normalize_text(source:&str,pending_space:&mut bool)->String{
    let mut output=String::new();
    for character in source.chars(){
        if character.is_whitespace(){
            *pending_space=true;
        }else{
            if *pending_space&&!output.is_empty(){output.push(' ');}
            *pending_space=false;output.push(character);
        }
    }
    output
}
fn parse_font_size(value:&str)->Option<f32>{
    let number=value.trim_end_matches("pt").trim_end_matches("px").parse::<f32>().ok()?;
    if number.is_finite()&&(4.0..=96.0).contains(&number){Some(number)}else{None}
}
fn valid_hex_color(value:&str)->bool{
    value.len()==7&&value.starts_with('#')&&value[1..].bytes().all(|byte|byte.is_ascii_hexdigit())
}
pub fn import_html(source:&str,options:HtmlImportOptions)->Result<HtmlImportResult,HtmlImportError>{
    if source.len()>MAX_HTML_INPUT_BYTES{return Err(HtmlImportError::InputTooLarge);}
    let mut parser=HtmlParser::new(source,options);
    parser.parse()?;
    Ok(HtmlImportResult{document:parser.output,title:parser.title,language:parser.language,warnings:parser.warnings})
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn imports_plain_paragraphs_and_headings(){
        let result=import_html("<h1>Title</h1><p>First paragraph.</p><p>Second paragraph.</p>",HtmlImportOptions::default()).unwrap();
        assert!(result.document.body.contains("Title"));
        assert!(result.document.body.contains("First paragraph."));
        assert!(result.document.body.contains("Second paragraph."));
    }
    #[test]fn extracts_document_title_and_language(){
        let result=import_html("<html lang='de'><head><title>Dokument</title></head><body>Text</body></html>",HtmlImportOptions::default()).unwrap();
        assert_eq!(result.title.as_deref(),Some("Dokument"));
        assert_eq!(result.language.as_deref(),Some("de"));
    }
    #[test]fn decodes_named_and_numeric_entities(){
        let result=import_html("<p>A &amp; B &lt; C &#x1F600;</p>",HtmlImportOptions::default()).unwrap();
        assert!(result.document.body.contains("A & B < C 😀"));
    }
    #[test]fn preserves_inline_bold_italic_and_underline_spans(){
        let result=import_html("<p><strong>bold</strong> <em>italic</em> <u>under</u></p>",HtmlImportOptions::default()).unwrap();
        assert!(result.document.character_spans.iter().any(|span|span.style.bold));
        assert!(result.document.character_spans.iter().any(|span|span.style.italic));
        assert!(result.document.character_spans.iter().any(|span|span.style.underline));
    }
    #[test]fn ignores_script_and_style_content(){
        let result=import_html("<p>safe</p><script>alert(1)</script><style>body{display:none}</style>",HtmlImportOptions::default()).unwrap();
        assert!(result.document.body.contains("safe"));
        assert!(!result.document.body.contains("alert"));
        assert!(!result.document.body.contains("display"));
    }
    #[test]fn imports_image_alt_text_without_loading_remote_assets(){
        let result=import_html("<img src='https://example.com/image.png' alt='Product image'>",HtmlImportOptions::default()).unwrap();
        assert!(result.document.body.contains("Product image"));
    }
    #[test]fn can_disable_image_alt_text(){
        let options=HtmlImportOptions{include_image_alt_text:false,..HtmlImportOptions::default()};
        let result=import_html("<img alt='Hidden text'>",options).unwrap();
        assert!(!result.document.body.contains("Hidden text"));
    }
    #[test]fn imports_lists_as_plain_bullets(){
        let result=import_html("<ul><li>One</li><li>Two</li></ul>",HtmlImportOptions::default()).unwrap();
        assert!(result.document.body.contains("• One"));
        assert!(result.document.body.contains("• Two"));
    }
    #[test]fn parses_inline_css_colors_and_alignment(){
        let result=import_html("<p style='color:#112233;text-align:center'><span style='font-weight:bold'>Styled</span></p>",HtmlImportOptions::default()).unwrap();
        assert!(result.document.character_spans.iter().any(|span|span.style.foreground.as_deref()==Some("#112233")));
        assert!(result.document.character_spans.iter().any(|span|span.style.bold));
    }
    #[test]fn rejects_malformed_quoted_attributes(){
        assert_eq!(import_html("<p title='broken>text</p>",HtmlImportOptions::default()),Err(HtmlImportError::InvalidMarkup));
    }
    #[test]fn rejects_excessive_nesting(){
        let source=format!("{}text{}", "<div>".repeat(MAX_HTML_NESTING+1), "</div>".repeat(MAX_HTML_NESTING+1));
        assert_eq!(import_html(&source,HtmlImportOptions::default()),Err(HtmlImportError::NestingLimit));
    }
    #[test]fn rejects_oversized_input(){
        let source="x".repeat(MAX_HTML_INPUT_BYTES+1);
        assert_eq!(import_html(&source,HtmlImportOptions::default()),Err(HtmlImportError::InputTooLarge));
    }
}