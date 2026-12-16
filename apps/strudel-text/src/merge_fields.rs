//! Bounded, deterministic merge-field rendering for StrudelText.
use std::collections::BTreeMap;
#[derive(Debug,Clone,Copy,PartialEq,Eq)] pub enum MissingFieldPolicy{Error,KeepToken,Empty}
#[derive(Debug,Clone,PartialEq,Eq)] pub struct MergeOptions{pub missing:MissingFieldPolicy,pub max_output_bytes:usize,pub max_tokens:usize}
impl Default for MergeOptions{fn default()->Self{Self{missing:MissingFieldPolicy::Error,max_output_bytes:8*1024*1024,max_tokens:100_000}}}
#[derive(Debug,Clone,PartialEq,Eq)] pub struct MergeReport{pub output:String,pub replacements:usize,pub missing_fields:Vec<String>,pub output_bytes:usize}
#[derive(Debug,Clone,PartialEq,Eq)] pub enum MergeError{UnclosedToken{byte:usize},EmptyField{byte:usize},InvalidFilter{filter:String},TooManyTokens{limit:usize},OutputLimit{limit:usize}}
impl std::fmt::Display for MergeError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{write!(f,"{self:?}")}}
impl std::error::Error for MergeError{}
pub fn render(template:&str,values:&BTreeMap<String,String>,options:&MergeOptions)->Result<MergeReport,MergeError>{
 let mut output=String::with_capacity(template.len().min(options.max_output_bytes));let mut missing_fields=Vec::new();let mut replacements=0;let mut cursor=0;let mut token_count=0;
 while cursor<template.len(){let rest=&template[cursor..];if rest.starts_with(r"\{{"){push(&mut output,"{{",options.max_output_bytes)?;cursor+=3;continue;}
  let Some(relative)=rest.find("{{")else{push(&mut output,rest,options.max_output_bytes)?;break;};let open=cursor+relative;push(&mut output,&template[cursor..open],options.max_output_bytes)?;
  let start=open+2;let Some(offset)=template[start..].find("}}")else{return Err(MergeError::UnclosedToken{byte:open});};let end=start+offset;token_count+=1;if token_count>options.max_tokens{return Err(MergeError::TooManyTokens{limit:options.max_tokens});}
  let token=template[start..end].trim();let(field,filters)=parse(token,open)?;let original=&template[open..end+2];
  if let Some(value)=values.get(field){let mut rendered=value.clone();for filter in filters{rendered=apply(rendered,filter)?;}push(&mut output,&rendered,options.max_output_bytes)?;replacements+=1;}
  else{missing_fields.push(field.to_owned());match options.missing{MissingFieldPolicy::Error=>return Err(MergeError::EmptyField{byte:open}),MissingFieldPolicy::KeepToken=>push(&mut output,original,options.max_output_bytes)?,MissingFieldPolicy::Empty=>{}}}
  cursor=end+2;
 }
 let output_bytes=output.len();Ok(MergeReport{output,replacements,missing_fields,output_bytes})
}
fn parse(token:&str,byte:usize)->Result<(&str,Vec<&str>),MergeError>{let mut p=token.split('|');let field=p.next().unwrap_or_default().trim();if field.is_empty()||!field.chars().all(|c|c.is_alphanumeric()||matches!(c,'_'|'-'|'.')){return Err(MergeError::EmptyField{byte});}let filters:Vec<_>=p.map(str::trim).collect();if filters.iter().any(|f|f.is_empty()){return Err(MergeError::InvalidFilter{filter:String::new()});}Ok((field,filters))}
fn apply(value:String,filter:&str)->Result<String,MergeError>{match filter{"upper"=>Ok(value.to_uppercase()),"lower"=>Ok(value.to_lowercase()),"trim"=>Ok(value.trim().to_owned()),"title"=>Ok(title(&value)),"html"=>Ok(html(&value)),v=>Err(MergeError::InvalidFilter{filter:v.into()})}}
fn title(s:&str)->String{let mut out=String::with_capacity(s.len());let mut start=true;for c in s.chars(){if c.is_alphanumeric(){if start{out.extend(c.to_uppercase())}else{out.extend(c.to_lowercase())}start=false}else{out.push(c);start=true}}out}
fn html(s:&str)->String{let mut out=String::with_capacity(s.len());for c in s.chars(){match c{'&'=>out.push_str("&amp;"),'<'=>out.push_str("&lt;"),'>'=>out.push_str("&gt;"),'"'=>out.push_str("&quot;"),'\''=>out.push_str("&#39;"),_=>out.push(c)}}out}
fn push(out:&mut String,value:&str,limit:usize)->Result<(),MergeError>{if out.len().saturating_add(value.len())>limit{return Err(MergeError::OutputLimit{limit});}out.push_str(value);Ok(())}
#[cfg(test)]mod tests{use super::*;fn values()->BTreeMap<String,String>{BTreeMap::from([("name".into(),"  jURI hÖLZL ".into()),("city".into(),"Bolzano".into()),("unsafe".into(),"<script>alert('x')</script>".into())])}
#[test]fn filtered_fields(){let r=render("Hi {{name|trim|title}} from {{city|upper}}",&values(),&MergeOptions::default()).unwrap();assert_eq!(r.output,"Hi Juri Hölzl from BOLZANO");assert_eq!(r.replacements,2);}
#[test]fn escaped_opening(){assert_eq!(render(r"Literal \{{name}}",&values(),&MergeOptions::default()).unwrap().output,"Literal {{name}}");}
#[test]fn missing_policy(){let o=MergeOptions{missing:MissingFieldPolicy::KeepToken,..Default::default()};assert_eq!(render("{{x}}",&values(),&o).unwrap().output,"{{x}}");}
#[test]fn html_escaping(){assert_eq!(render("{{unsafe|html}}",&values(),&MergeOptions::default()).unwrap().output,"&lt;script&gt;alert(&#39;x&#39;)&lt;/script&gt;");}
#[test]fn output_limit(){let o=MergeOptions{max_output_bytes:2,..Default::default()};assert_eq!(render("abc",&values(),&o),Err(MergeError::OutputLimit{limit:2}));}
#[test]fn token_limit(){let o=MergeOptions{max_tokens:1,..Default::default()};assert_eq!(render("{{city}}{{city}}",&values(),&o),Err(MergeError::TooManyTokens{limit:1}));}
#[test]fn malformed_tokens(){assert!(matches!(render("{{x",&values(),&MergeOptions::default()),Err(MergeError::UnclosedToken{..})));assert!(matches!(render("{{x|unknown}}",&values(),&MergeOptions::default()),Err(MergeError::InvalidFilter{..})));}
}