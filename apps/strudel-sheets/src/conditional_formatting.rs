//! Ordered conditional-format rules evaluated without mutating workbook cells.
use serde::{Deserialize, Serialize};
use crate::workbook::{CellCoord,CellInput,CellValue};
pub const MAX_CONDITIONAL_RULES:usize=256;
pub const MAX_CONDITIONAL_RANGE_CELLS:usize=250_000;
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]#[serde(rename_all="snake_case")]pub enum NumericOperator{Equal,NotEqual,Less,LessOrEqual,Greater,GreaterOrEqual,Between,Outside}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]#[serde(rename_all="snake_case")]pub enum TextOperator{Contains,NotContains,StartsWith,EndsWith,Equals}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]#[serde(rename_all="snake_case")]pub enum ColorScale{TwoColor,ThreeColor}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize,Default)]#[serde(default)]pub struct CellStyleOverlay{pub text_color:Option<String>,pub fill_color:Option<String>,pub bold:Option<bool>,pub italic:Option<bool>,pub underline:Option<bool>}
impl CellStyleOverlay{
 pub fn validate(&self)->Result<(),ConditionalError>{for color in [&self.text_color,&self.fill_color].into_iter().flatten(){if color.len()!=7||!color.starts_with('#')||!color[1..].bytes().all(|byte|byte.is_ascii_hexdigit()){return Err(ConditionalError::InvalidColor);}}Ok(())}
 fn merge(&mut self,other:&Self){if other.text_color.is_some(){self.text_color.clone_from(&other.text_color);}if other.fill_color.is_some(){self.fill_color.clone_from(&other.fill_color);}if other.bold.is_some(){self.bold=other.bold;}if other.italic.is_some(){self.italic=other.italic;}if other.underline.is_some(){self.underline=other.underline;}}
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]pub struct CellRange{pub first_row:u32,pub last_row:u32,pub first_column:u32,pub last_column:u32}
impl CellRange{
 pub fn validate(&self)->Result<(),ConditionalError>{if self.first_row==0||self.first_column==0||self.last_row<self.first_row||self.last_column<self.first_column||self.last_row>1_000_000||self.last_column>16_384{return Err(ConditionalError::InvalidRange);}let cells=(self.last_row-self.first_row+1) as usize*(self.last_column-self.first_column+1) as usize;if cells>MAX_CONDITIONAL_RANGE_CELLS{Err(ConditionalError::ResourceLimit)}else{Ok(())}}
 pub fn contains(&self,coordinate:CellCoord)->bool{coordinate.row>=self.first_row&&coordinate.row<=self.last_row&&coordinate.column>=self.first_column&&coordinate.column<=self.last_column}
}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]#[serde(tag="kind",rename_all="snake_case")]pub enum ConditionalCondition{
 Numeric{operator:NumericOperator,first:f64,second:f64},
 Text{operator:TextOperator,pattern:String,case_sensitive:bool},
 Blank{is_blank:bool},
 Duplicate,
 TopPercent{percent:u8,highest:bool},
}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]pub struct ConditionalRule{pub id:u64,pub sheet_index:usize,pub range:CellRange,pub condition:ConditionalCondition,pub style:CellStyleOverlay,pub priority:u16,pub stop_if_true:bool,pub enabled:bool}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum ConditionalError{InvalidRange,InvalidColor,InvalidCondition,ResourceLimit,DuplicateId}
impl std::fmt::Display for ConditionalError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidRange=>"conditional-format range is invalid",Self::InvalidColor=>"conditional-format color must be #RRGGBB",Self::InvalidCondition=>"conditional-format condition is invalid",Self::ResourceLimit=>"conditional-format rules exceed configured limits",Self::DuplicateId=>"conditional-format rule ID already exists"})}}
impl std::error::Error for ConditionalError{}
impl ConditionalRule{
 pub fn validate(&self)->Result<(),ConditionalError>{self.range.validate()?;self.style.validate()?;match &self.condition{
  ConditionalCondition::Numeric{first,second,..}=>if !first.is_finite()||!second.is_finite()||first>second{return Err(ConditionalError::InvalidCondition);},
  ConditionalCondition::Text{pattern,..}=>if pattern.len()>4096{return Err(ConditionalError::InvalidCondition);},
  ConditionalCondition::TopPercent{percent,..}=>if !(1..=100).contains(percent){return Err(ConditionalError::InvalidCondition);},_=>{}
 }Ok(())}
}
#[derive(Debug,Clone,PartialEq,Default,Serialize,Deserialize)]pub struct ConditionalFormatSet{pub rules:Vec<ConditionalRule>,#[serde(default)]next_id:u64}
#[derive(Debug,Clone,PartialEq,Default)]pub struct ConditionalContext{pub duplicate_values:Vec<String>,pub numeric_rank:Option<(usize,usize)>}
impl ConditionalFormatSet{
 pub fn add(&mut self,mut rule:ConditionalRule)->Result<u64,ConditionalError>{if self.rules.len()>=MAX_CONDITIONAL_RULES{return Err(ConditionalError::ResourceLimit);}rule.validate()?;if rule.id==0{self.next_id=self.next_id.max(self.rules.iter().map(|existing|existing.id).max().unwrap_or(0));self.next_id=self.next_id.checked_add(1).ok_or(ConditionalError::ResourceLimit)?;rule.id=self.next_id;}if self.rules.iter().any(|existing|existing.id==rule.id){return Err(ConditionalError::DuplicateId);}self.next_id=self.next_id.max(rule.id);let id=rule.id;self.rules.push(rule);self.rules.sort_by_key(|item|item.priority);Ok(id)}
 pub fn remove(&mut self,id:u64)->bool{let before=self.rules.len();self.rules.retain(|rule|rule.id!=id);before!=self.rules.len()}
 pub fn set_enabled(&mut self,id:u64,enabled:bool)->Result<(),ConditionalError>{let rule=self.rules.iter_mut().find(|rule|rule.id==id).ok_or(ConditionalError::InvalidCondition)?;rule.enabled=enabled;Ok(())}
 pub fn evaluate(&self,sheet_index:usize,coordinate:CellCoord,input:&CellInput,value:Option<&CellValue>,context:&ConditionalContext)->CellStyleOverlay{
  let mut result=CellStyleOverlay{text_color:None,fill_color:None,bold:None,italic:None,underline:None};
  for rule in self.rules.iter().filter(|rule|rule.enabled&&rule.sheet_index==sheet_index&&rule.range.contains(coordinate)){
   if condition_matches(&rule.condition,input,value,context){result.merge(&rule.style);if rule.stop_if_true{break;}}
  }result
 }
 pub fn validate_all(&self)->Result<(),ConditionalError>{if self.rules.len()>MAX_CONDITIONAL_RULES{return Err(ConditionalError::ResourceLimit);}let mut ids=std::collections::HashSet::new();for rule in &self.rules{rule.validate()?;if rule.id==0||!ids.insert(rule.id){return Err(ConditionalError::DuplicateId);}}Ok(())}
}
fn text_of(input:&CellInput,value:Option<&CellValue>)->Option<String>{match input{CellInput::Text(text)=>Some(text.clone()),CellInput::Number(number)=>Some(number.to_string()),CellInput::Formula(_)=>match value?{CellValue::Text(text)=>Some(text.clone()),CellValue::Number(number)=>Some(number.to_string())},CellInput::Blank=>None}}
fn number_of(input:&CellInput,value:Option<&CellValue>)->Option<f64>{match input{CellInput::Number(number)=>Some(*number),CellInput::Formula(_)=>match value?{CellValue::Number(number)=>Some(*number),CellValue::Text(_)=>None},_=>None}}
fn condition_matches(condition:&ConditionalCondition,input:&CellInput,value:Option<&CellValue>,context:&ConditionalContext)->bool{match condition{
 ConditionalCondition::Blank{is_blank}=>matches!(input,CellInput::Blank)==*is_blank,
 ConditionalCondition::Duplicate=>text_of(input,value).is_some_and(|text|context.duplicate_values.iter().filter(|candidate|**candidate==text).count()>1),
 ConditionalCondition::Numeric{operator,first,second}=>number_of(input,value).is_some_and(|number|match operator{NumericOperator::Equal=>number==*first,NumericOperator::NotEqual=>number!=*first,NumericOperator::Less=>number<*first,NumericOperator::LessOrEqual=>number<=*first,NumericOperator::Greater=>number>*first,NumericOperator::GreaterOrEqual=>number>=*first,NumericOperator::Between=>number>=*first&&number<=*second,NumericOperator::Outside=>number<*first||number>*second}),
 ConditionalCondition::Text{operator,pattern,case_sensitive}=>text_of(input,value).is_some_and(|text|{let(text,pattern)=if *case_sensitive{(text,pattern.clone())}else{(text.to_lowercase(),pattern.to_lowercase())};match operator{TextOperator::Contains=>text.contains(&pattern),TextOperator::NotContains=>!text.contains(&pattern),TextOperator::StartsWith=>text.starts_with(&pattern),TextOperator::EndsWith=>text.ends_with(&pattern),TextOperator::Equals=>text==pattern}}),
 ConditionalCondition::TopPercent{percent,highest}=>context.numeric_rank.is_some_and(|(rank,total)|{if total==0{return false;}let threshold=((total as f64*(*percent as f64/100.0)).ceil() as usize).max(1);if *highest{rank>=total.saturating_sub(threshold).saturating_add(1)}else{rank<=threshold}}),
}}
#[cfg(test)]mod tests{
 use super::*;fn range()->CellRange{CellRange{first_row:1,last_row:20,first_column:1,last_column:5}}
 fn rule(condition:ConditionalCondition,fill:&str,priority:u16)->ConditionalRule{ConditionalRule{id:0,sheet_index:0,range:range(),condition,style:CellStyleOverlay{text_color:None,fill_color:Some(fill.into()),bold:None,italic:None,underline:None},priority,stop_if_true:false,enabled:true}}
 #[test]fn validates_cell_ranges_and_resource_limits(){assert!(range().validate().is_ok());assert_eq!(CellRange{last_row:1_000_000,last_column:16_384,..range()}.validate(),Err(ConditionalError::ResourceLimit));}
 #[test]fn generated_ids_recover_from_missing_or_stale_counter(){let mut set=ConditionalFormatSet::default();let mut existing=rule(ConditionalCondition::Blank{is_blank:true},"#FFFFFF",1);existing.id=41;set.rules.push(existing);let generated=set.add(rule(ConditionalCondition::Blank{is_blank:false},"#000000",2)).unwrap();assert_eq!(generated,42);}
 #[test]fn adds_rules_with_stable_generated_ids(){let mut set=ConditionalFormatSet::default();let id=set.add(rule(ConditionalCondition::Blank{is_blank:true},"#FFFFFF",1)).unwrap();assert_ne!(id,0);assert_eq!(set.rules.len(),1);}
 #[test]fn rejects_duplicate_ids_and_invalid_colors(){let mut set=ConditionalFormatSet::default();let mut item=rule(ConditionalCondition::Blank{is_blank:true},"#fff",1);item.id=5;assert_eq!(set.add(item.clone()),Err(ConditionalError::InvalidColor));item.style.fill_color=Some("#FFFFFF".into());set.add(item.clone()).unwrap();assert_eq!(set.add(item),Err(ConditionalError::DuplicateId));}
 #[test]fn numeric_rules_match_boundary_values(){let condition=ConditionalCondition::Numeric{operator:NumericOperator::Between,first:5.0,second:10.0};assert!(condition_matches(&condition,&CellInput::Number(5.0),None,&ConditionalContext::default()));assert!(!condition_matches(&condition,&CellInput::Number(4.0),None,&ConditionalContext::default()));}
 #[test]fn text_rules_respect_case_sensitivity(){let condition=ConditionalCondition::Text{operator:TextOperator::Contains,pattern:"ABC".into(),case_sensitive:false};assert!(condition_matches(&condition,&CellInput::Text("abc".into()),None,&ConditionalContext::default()));}
 #[test]fn duplicate_rules_require_multiple_equal_values(){let context=ConditionalContext{duplicate_values:vec!["x".into(),"x".into(),"y".into()],numeric_rank:None};assert!(condition_matches(&ConditionalCondition::Duplicate,&CellInput::Text("x".into()),None,&context));assert!(!condition_matches(&ConditionalCondition::Duplicate,&CellInput::Text("y".into()),None,&context));}
 #[test]fn top_percent_uses_rank_and_total(){let condition=ConditionalCondition::TopPercent{percent:10,highest:true};assert!(condition_matches(&condition,&CellInput::Number(99.0),None,&ConditionalContext{duplicate_values:vec![],numeric_rank:Some((99,100))}));}
 #[test]fn priority_and_stop_if_true_control_style_overlay(){let mut set=ConditionalFormatSet::default();let mut first=rule(ConditionalCondition::Numeric{operator:NumericOperator::Greater,first:0.0,second:0.0},"#FF0000",1);first.stop_if_true=true;set.add(first).unwrap();set.add(rule(ConditionalCondition::Numeric{operator:NumericOperator::Greater,first:0.0,second:0.0},"#00FF00",2)).unwrap();let style=set.evaluate(0,CellCoord{row:1,column:1},&CellInput::Number(3.0),None,&ConditionalContext::default());assert_eq!(style.fill_color,Some("#FF0000".into()));}
 #[test]fn disabled_rules_are_skipped(){let mut set=ConditionalFormatSet::default();let id=set.add(rule(ConditionalCondition::Blank{is_blank:true},"#FFFFFF",1)).unwrap();set.set_enabled(id,false).unwrap();assert_eq!(set.evaluate(0,CellCoord{row:1,column:1},&CellInput::Blank,None,&ConditionalContext::default()).fill_color,None);}
}
