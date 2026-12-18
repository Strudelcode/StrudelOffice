//! Reusable spreadsheet input-validation rules and deterministic error messages.
use std::ops::RangeInclusive;
use serde::{Deserialize, Serialize};

pub const MAX_LIST_ITEMS:usize=256;
pub const MAX_LIST_ITEM_BYTES:usize=255;
pub const MAX_RULE_TEXT_BYTES:usize=4_096;

#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum ValidationSeverity{Stop,Warning,Information}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum NumberConstraint{Between,NotBetween,Equal,NotEqual,GreaterThan,GreaterOrEqual,LessThan,LessOrEqual}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum TextConstraint{Contains,DoesNotContain,BeginsWith,EndsWith,Exact}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum BlankPolicy{Allow,Reject}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(tag="kind",rename_all="snake_case")]
pub enum ValidationRule{
    Any{blank:BlankPolicy},
    WholeNumber{constraint:NumberConstraint,minimum:i64,maximum:i64,blank:BlankPolicy},
    Decimal{constraint:NumberConstraint,minimum:f64,maximum:f64,blank:BlankPolicy},
    TextLength{constraint:NumberConstraint,minimum:usize,maximum:usize,blank:BlankPolicy},
    List{values:Vec<String>,case_sensitive:bool,allow_custom:bool,blank:BlankPolicy},
    Text{constraint:TextConstraint,pattern:String,case_sensitive:bool,blank:BlankPolicy},
    DateSerial{minimum:f64,maximum:f64,blank:BlankPolicy},
}
#[derive(Debug,Clone,PartialEq)]
pub struct ValidationMessage{pub title:String,pub message:String,pub severity:ValidationSeverity}
#[derive(Debug,Clone,PartialEq)]
pub struct ValidationOutcome{pub accepted:bool,pub message:Option<ValidationMessage>}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum ValidationError{InvalidBounds,EmptyList,TooManyItems,ItemTooLong,PatternTooLong,NonFiniteBound}
impl std::fmt::Display for ValidationError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidBounds=>"validation bounds are invalid",Self::EmptyList=>"validation list must contain at least one item",Self::TooManyItems=>"validation list contains too many items",Self::ItemTooLong=>"validation list item is too long",Self::PatternTooLong=>"validation text pattern is too long",Self::NonFiniteBound=>"validation numeric bounds must be finite"})}}
impl std::error::Error for ValidationError{}

fn compare(value:f64,min:f64,max:f64,constraint:NumberConstraint)->bool{match constraint{
    NumberConstraint::Between=>value>=min&&value<=max,NumberConstraint::NotBetween=>value<min||value>max,
    NumberConstraint::Equal=>value==min,NumberConstraint::NotEqual=>value!=min,
    NumberConstraint::GreaterThan=>value>min,NumberConstraint::GreaterOrEqual=>value>=min,
    NumberConstraint::LessThan=>value<min,NumberConstraint::LessOrEqual=>value<=min,
}}
fn validate_bounds(min:f64,max:f64)->Result<(),ValidationError>{if !min.is_finite()||!max.is_finite(){Err(ValidationError::NonFiniteBound)}else if min>max{Err(ValidationError::InvalidBounds)}else{Ok(())}}
impl ValidationRule{
    pub fn validate_definition(&self)->Result<(),ValidationError>{match self{
        Self::Any{..}=>Ok(()),
        Self::WholeNumber{minimum,maximum,..}=>if minimum>maximum{Err(ValidationError::InvalidBounds)}else{Ok(())},
        Self::Decimal{minimum,maximum,..}|Self::DateSerial{minimum,maximum,..}=>validate_bounds(*minimum,*maximum),
        Self::TextLength{minimum,maximum,..}=>if minimum>maximum{Err(ValidationError::InvalidBounds)}else{Ok(())},
        Self::List{values,..}=>{if values.is_empty(){return Err(ValidationError::EmptyList);}if values.len()>MAX_LIST_ITEMS{return Err(ValidationError::TooManyItems);}if values.iter().any(|item|item.len()>MAX_LIST_ITEM_BYTES){return Err(ValidationError::ItemTooLong);}Ok(())},
        Self::Text{pattern,..}=>if pattern.len()>MAX_RULE_TEXT_BYTES{Err(ValidationError::PatternTooLong)}else{Ok(())},
    }}
    pub fn evaluate(&self,value:&str)->ValidationOutcome{
        let blank=value.trim().is_empty();
        let blank_policy=match self{Self::Any{blank}|Self::WholeNumber{blank,..}|Self::Decimal{blank,..}|Self::TextLength{blank,..}|Self::List{blank,..}|Self::Text{blank,..}|Self::DateSerial{blank,..}=>*blank};
        if blank{return self.outcome(blank_policy==BlankPolicy::Allow,"A value is required.");}
        let accepted=match self{
            Self::Any{..}=>true,
            Self::WholeNumber{constraint,minimum,maximum,..}=>value.trim().parse::<i64>().ok().is_some_and(|n|compare(n as f64,*minimum as f64,*maximum as f64,*constraint)),
            Self::Decimal{constraint,minimum,maximum,..}=>value.trim().parse::<f64>().ok().filter(|n|n.is_finite()).is_some_and(|n|compare(n,*minimum,*maximum,*constraint)),
            Self::TextLength{constraint,minimum,maximum,..}=>{let length=value.chars().count();compare(length as f64,*minimum as f64,*maximum as f64,*constraint)},
            Self::List{values,case_sensitive,allow_custom,..}=>*allow_custom||values.iter().any(|item|if *case_sensitive{item==value}else{item.eq_ignore_ascii_case(value)}),
            Self::Text{constraint,pattern,case_sensitive,..}=>{let (value,pattern)=if *case_sensitive{(value.to_owned(),pattern.clone())}else{(value.to_lowercase(),pattern.to_lowercase())};match constraint{TextConstraint::Contains=>value.contains(&pattern),TextConstraint::DoesNotContain=>!value.contains(&pattern),TextConstraint::BeginsWith=>value.starts_with(&pattern),TextConstraint::EndsWith=>value.ends_with(&pattern),TextConstraint::Exact=>value==pattern}},
            Self::DateSerial{minimum,maximum,..}=>value.trim().parse::<f64>().ok().filter(|n|n.is_finite()).is_some_and(|n|n>=*minimum&&n<=*maximum),
        };
        self.outcome(accepted,"The entered value does not satisfy this cell's validation rule.")
    }
    fn outcome(&self,accepted:bool,message:&str)->ValidationOutcome{ValidationOutcome{accepted,message:if accepted{None}else{Some(ValidationMessage{title:"Invalid value".into(),message:message.into(),severity:ValidationSeverity::Stop})}}}
}
pub fn numeric_range(minimum:f64,maximum:f64)->Result<RangeInclusive<f64>,ValidationError>{validate_bounds(minimum,maximum)?;Ok(minimum..=maximum)}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn accepts_any_value_and_can_reject_blank(){assert!(ValidationRule::Any{blank:BlankPolicy::Allow}.evaluate("anything").accepted);assert!(!ValidationRule::Any{blank:BlankPolicy::Reject}.evaluate("").accepted);}
    #[test]fn whole_number_requires_integral_input(){let rule=ValidationRule::WholeNumber{constraint:NumberConstraint::Between,minimum:1,maximum:10,blank:BlankPolicy::Reject};assert!(rule.evaluate("5").accepted);assert!(!rule.evaluate("5.5").accepted);assert!(!rule.evaluate("11").accepted);}
    #[test]fn decimal_rules_support_all_comparison_modes(){for(constraint,expected)in[(NumberConstraint::Equal,true),(NumberConstraint::NotEqual,false),(NumberConstraint::GreaterThan,false),(NumberConstraint::GreaterOrEqual,true),(NumberConstraint::LessThan,false),(NumberConstraint::LessOrEqual,true),(NumberConstraint::Between,true),(NumberConstraint::NotBetween,false)]{let rule=ValidationRule::Decimal{constraint,minimum:5.0,maximum:5.0,blank:BlankPolicy::Allow};assert_eq!(rule.evaluate("5").accepted,expected);}}
    #[test]fn text_length_counts_unicode_characters_not_bytes(){let rule=ValidationRule::TextLength{constraint:NumberConstraint::Between,minimum:1,maximum:1,blank:BlankPolicy::Reject};assert!(rule.evaluate("🦀").accepted);}
    #[test]fn list_validation_can_ignore_case_or_allow_custom_entries(){let strict=ValidationRule::List{values:vec!["North".into()],case_sensitive:false,allow_custom:false,blank:BlankPolicy::Reject};assert!(strict.evaluate("north").accepted);assert!(!strict.evaluate("South").accepted);let open=ValidationRule::List{allow_custom:true,..strict};assert!(open.evaluate("South").accepted);}
    #[test]fn text_rules_support_literal_contains_prefix_suffix_and_exact(){let rule=ValidationRule::Text{constraint:TextConstraint::Contains,pattern:"Office".into(),case_sensitive:false,blank:BlankPolicy::Allow};assert!(rule.evaluate("StrudelOffice").accepted);assert!(!rule.evaluate("Sheets").accepted);}
    #[test]fn date_serial_is_a_bounded_finite_number(){let rule=ValidationRule::DateSerial{minimum:1.0,maximum:50_000.0,blank:BlankPolicy::Reject};assert!(rule.evaluate("45000").accepted);assert!(!rule.evaluate("NaN").accepted);}
    #[test]fn invalid_rule_definitions_are_rejected(){assert_eq!(ValidationRule::Decimal{constraint:NumberConstraint::Between,minimum:f64::NAN,maximum:1.0,blank:BlankPolicy::Allow}.validate_definition(),Err(ValidationError::NonFiniteBound));assert_eq!(ValidationRule::List{values:vec![],case_sensitive:false,allow_custom:false,blank:BlankPolicy::Allow}.validate_definition(),Err(ValidationError::EmptyList));}
    #[test]fn oversized_lists_are_rejected_before_use(){let rule=ValidationRule::List{values:(0..MAX_LIST_ITEMS+1).map(|i|i.to_string()).collect(),case_sensitive:false,allow_custom:false,blank:BlankPolicy::Allow};assert_eq!(rule.validate_definition(),Err(ValidationError::TooManyItems));}
    #[test]fn validation_messages_are_only_created_for_rejected_values(){let rule=ValidationRule::WholeNumber{constraint:NumberConstraint::GreaterThan,minimum:0,maximum:100,blank:BlankPolicy::Reject};assert!(rule.evaluate("1").message.is_none());assert_eq!(rule.evaluate("-1").message.unwrap().severity,ValidationSeverity::Stop);}
}
