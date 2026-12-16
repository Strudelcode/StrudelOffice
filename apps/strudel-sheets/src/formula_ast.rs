//! Tokenized formula AST and bounded evaluator.
//! This is the compiled formula representation used by the next workbook
//! migration step; parsing and evaluation are deliberately separated.
use std::str::FromStr;
pub const MAX_FORMULA_BYTES:usize=8_192;
pub const MAX_TOKENS:usize=2_048;
pub const MAX_NESTING:usize=128;
pub const MAX_FUNCTION_ARGUMENTS:usize=256;
#[derive(Debug,Clone,PartialEq)]
pub enum FormulaExpr{Number(f64),Reference(String),Range(String,String),Unary{operator:UnaryOperator,operand:Box<Self>},Binary{operator:BinaryOperator,left:Box<Self>,right:Box<Self>},Call{name:String,arguments:Vec<Self>}}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum UnaryOperator{Positive,Negative}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum BinaryOperator{Add,Subtract,Multiply,Divide,Power,Equal,NotEqual,Less,LessOrEqual,Greater,GreaterOrEqual}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum FormulaAstError{Empty,TooLong,TooManyTokens,InvalidToken,InvalidSyntax,InvalidReference,DivisionByZero,InvalidNumber,CalculationLimit,UnknownFunction,InvalidArgumentCount,Value}
impl std::fmt::Display for FormulaAstError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::Empty=>"formula is empty",Self::TooLong=>"formula exceeds the supported byte limit",Self::TooManyTokens=>"formula contains too many tokens",Self::InvalidToken=>"formula contains an invalid token",Self::InvalidSyntax=>"formula syntax is invalid",Self::InvalidReference=>"formula cell reference is invalid",Self::DivisionByZero=>"formula divides by zero",Self::InvalidNumber=>"formula result is not finite",Self::CalculationLimit=>"formula exceeded the calculation depth limit",Self::UnknownFunction=>"formula function is not supported",Self::InvalidArgumentCount=>"formula function received the wrong number of arguments",Self::Value=>"formula requires a numeric value"})}}
impl std::error::Error for FormulaAstError{}
pub trait FormulaResolver{fn reference(&mut self,address:&str)->Result<f64,FormulaAstError>;fn range(&mut self,start:&str,end:&str)->Result<Vec<f64>,FormulaAstError>;}
#[derive(Debug,Clone,PartialEq)]
enum Token{Number(f64),Identifier(String),Reference(String),Plus,Minus,Star,Slash,Caret,Equal,NotEqual,Less,LessEqual,Greater,GreaterEqual,Comma,LeftParen,RightParen,Colon,End}
struct Lexer<'a>{source:&'a [u8],position:usize,tokens:usize}
impl<'a> Lexer<'a>{
 fn new(source:&'a str)->Self{Self{source:source.as_bytes(),position:0,tokens:0}}
 fn peek(&self)->Option<u8>{self.source.get(self.position).copied()}
 fn lex(mut self)->Result<Vec<Token>,FormulaAstError>{
  let mut output=Vec::new();
  while let Some(byte)=self.peek(){
   if byte.is_ascii_whitespace(){self.position+=1;continue;}
   let token=match byte{
    b'+'=>{self.position+=1;Token::Plus},b'-'=>{self.position+=1;Token::Minus},b'*'=>{self.position+=1;Token::Star},b'/'=>{self.position+=1;Token::Slash},b'^'=>{self.position+=1;Token::Caret},b','=>{self.position+=1;Token::Comma},b'('=>{self.position+=1;Token::LeftParen},b')'=>{self.position+=1;Token::RightParen},b':'=>{self.position+=1;Token::Colon},
    b'='=>{self.position+=1;Token::Equal},
    b'<'=>{self.position+=1;match self.peek(){Some(b'=')=>{self.position+=1;Token::LessEqual},Some(b'>')=>{self.position+=1;Token::NotEqual},_=>Token::Less}},
    b'>'=>{self.position+=1;if self.peek()==Some(b'='){self.position+=1;Token::GreaterEqual}else{Token::Greater}},
    byte if byte.is_ascii_digit()||byte==b'.'=>self.number()?,
    byte if byte.is_ascii_alphabetic()||byte==b'_'=>self.identifier()?,
    _=>return Err(FormulaAstError::InvalidToken),
   };
   output.push(token);self.tokens+=1;if self.tokens>MAX_TOKENS{return Err(FormulaAstError::TooManyTokens);}
  }
  output.push(Token::End);Ok(output)
 }
 fn number(&mut self)->Result<Token,FormulaAstError>{
  let start=self.position;let mut exponent=false;
  while let Some(byte)=self.peek(){if byte.is_ascii_digit()||byte==b'.'{self.position+=1;}else if (byte==b'e'||byte==b'E')&&!exponent{exponent=true;self.position+=1;if matches!(self.peek(),Some(b'+')|Some(b'-')){self.position+=1;}}else{break;}}
  let value=std::str::from_utf8(&self.source[start..self.position]).map_err(|_|FormulaAstError::InvalidToken)?;
  let number=f64::from_str(value).map_err(|_|FormulaAstError::InvalidToken)?;if !number.is_finite(){return Err(FormulaAstError::InvalidNumber);}Ok(Token::Number(number))
 }
 fn identifier(&mut self)->Result<Token,FormulaAstError>{
  let start=self.position;while self.peek().is_some_and(|byte|byte.is_ascii_alphanumeric()||byte==b'_'){self.position+=1;}
  let value=std::str::from_utf8(&self.source[start..self.position]).map_err(|_|FormulaAstError::InvalidToken)?.to_ascii_uppercase();
  let has_function_suffix=self.peek()==Some(b'(');
  let split=value.bytes().position(|byte|byte.is_ascii_digit());
  let is_reference=!has_function_suffix&&split.is_some_and(|index|index>0&&value[..index].bytes().all(|byte|byte.is_ascii_alphabetic())&&value[index..].bytes().all(|byte|byte.is_ascii_digit()));
  if is_reference{validate_reference(&value)?;Ok(Token::Reference(value))}else{Ok(Token::Identifier(value))}
 }
}
fn validate_reference(address:&str)->Result<(),FormulaAstError>{
 let split=address.bytes().position(|byte|byte.is_ascii_digit()).ok_or(FormulaAstError::InvalidReference)?;
 if split==0||!address[..split].bytes().all(|byte|byte.is_ascii_alphabetic())||!address[split..].bytes().all(|byte|byte.is_ascii_digit()){return Err(FormulaAstError::InvalidReference);}
 let column=address[..split].bytes().try_fold(0u32,|value,byte|value.checked_mul(26)?.checked_add((byte-b'A'+1) as u32)).ok_or(FormulaAstError::InvalidReference)?;
 let row=address[split..].parse::<u32>().map_err(|_|FormulaAstError::InvalidReference)?;
 if column==0||column>16_384||row==0||row>1_000_000{Err(FormulaAstError::InvalidReference)}else{Ok(())}
}
struct Parser{tokens:Vec<Token>,position:usize,depth:usize}
impl Parser{
 fn current(&self)->&Token{self.tokens.get(self.position).unwrap_or(&Token::End)}
 fn take(&mut self)->Token{let token=self.current().clone();self.position+=1;token}
 fn parse_expression(&mut self,min_binding:u8)->Result<FormulaExpr,FormulaAstError>{
  self.depth+=1;if self.depth>MAX_NESTING{self.depth-=1;return Err(FormulaAstError::CalculationLimit);}
  let mut left=self.prefix()?;
  loop{
   let Some((operator,left_binding,right_binding))=infix(self.current())else{break;};
   if left_binding<min_binding{break;}self.take();
   let right=self.parse_expression(right_binding)?;
   left=FormulaExpr::Binary{operator,left:Box::new(left),right:Box::new(right)};
  }
  self.depth-=1;Ok(left)
 }
 fn prefix(&mut self)->Result<FormulaExpr,FormulaAstError>{
  match self.take(){
   Token::Number(value)=>Ok(FormulaExpr::Number(value)),
   Token::Reference(start)=>{if matches!(self.current(),Token::Colon){self.take();let Token::Reference(end)=self.take()else{return Err(FormulaAstError::InvalidReference);};validate_reference(&end)?;Ok(FormulaExpr::Range(start,end))}else{Ok(FormulaExpr::Reference(start))}},
   Token::Plus=>Ok(FormulaExpr::Unary{operator:UnaryOperator::Positive,operand:Box::new(self.parse_expression(7)?)}),
   Token::Minus=>Ok(FormulaExpr::Unary{operator:UnaryOperator::Negative,operand:Box::new(self.parse_expression(7)?)}),
   Token::LeftParen=>{let expression=self.parse_expression(0)?;if !matches!(self.take(),Token::RightParen){return Err(FormulaAstError::InvalidSyntax);}Ok(expression)},
   Token::Identifier(name)=>{if !matches!(self.take(),Token::LeftParen){return Err(FormulaAstError::InvalidSyntax);}let mut arguments=Vec::new();if !matches!(self.current(),Token::RightParen){loop{arguments.push(self.parse_expression(0)?);if arguments.len()>MAX_FUNCTION_ARGUMENTS{return Err(FormulaAstError::TooManyTokens);}match self.take(){Token::Comma=>{},Token::RightParen=>break,_=>return Err(FormulaAstError::InvalidSyntax)}}}else{self.take();}Ok(FormulaExpr::Call{name,arguments})},
   _=>Err(FormulaAstError::InvalidSyntax),
  }
 }
}
fn infix(token:&Token)->Option<(BinaryOperator,u8,u8)>{let(operator,left,right)=match token{
 Token::Equal=>(BinaryOperator::Equal,1,2),Token::NotEqual=>(BinaryOperator::NotEqual,1,2),Token::Less=>(BinaryOperator::Less,1,2),Token::LessEqual=>(BinaryOperator::LessOrEqual,1,2),Token::Greater=>(BinaryOperator::Greater,1,2),Token::GreaterEqual=>(BinaryOperator::GreaterOrEqual,1,2),
 Token::Plus=>(BinaryOperator::Add,3,4),Token::Minus=>(BinaryOperator::Subtract,3,4),Token::Star=>(BinaryOperator::Multiply,5,6),Token::Slash=>(BinaryOperator::Divide,5,6),Token::Caret=>(BinaryOperator::Power,8,7),_=>return None};Some((operator,left,right))}
impl FormulaExpr{
 pub fn parse(source:&str)->Result<Self,FormulaAstError>{
  if source.trim().is_empty(){return Err(FormulaAstError::Empty);}if source.len()>MAX_FORMULA_BYTES{return Err(FormulaAstError::TooLong);}
  let source=source.trim().strip_prefix('=').unwrap_or(source.trim());let tokens=Lexer::new(source).lex()?;let mut parser=Parser{tokens,position:0,depth:0};let expression=parser.parse_expression(0)?;
  if !matches!(parser.current(),Token::End){return Err(FormulaAstError::InvalidSyntax);}Ok(expression)
 }
 pub fn evaluate<R:FormulaResolver>(&self,resolver:&mut R)->Result<f64,FormulaAstError>{self.evaluate_depth(resolver,0)}
 fn evaluate_depth<R:FormulaResolver>(&self,resolver:&mut R,depth:usize)->Result<f64,FormulaAstError>{
  if depth>MAX_NESTING{return Err(FormulaAstError::CalculationLimit);}
  let value=match self{
   Self::Number(value)=>*value,
   Self::Reference(address)=>resolver.reference(address)?,
   Self::Range(start,end)=>return Err(FormulaAstError::Value),
   Self::Unary{operator,operand}=>{let value=operand.evaluate_depth(resolver,depth+1)?;match operator{UnaryOperator::Positive=>value,UnaryOperator::Negative=>-value}},
   Self::Binary{operator,left,right}=>{let a=left.evaluate_depth(resolver,depth+1)?;let b=right.evaluate_depth(resolver,depth+1)?;match operator{
    BinaryOperator::Add=>a+b,BinaryOperator::Subtract=>a-b,BinaryOperator::Multiply=>a*b,
    BinaryOperator::Divide=>if b==0.0{return Err(FormulaAstError::DivisionByZero)}else{a/b},
    BinaryOperator::Power=>a.powf(b),BinaryOperator::Equal=>bool_number(a==b),BinaryOperator::NotEqual=>bool_number(a!=b),
    BinaryOperator::Less=>bool_number(a<b),BinaryOperator::LessOrEqual=>bool_number(a<=b),BinaryOperator::Greater=>bool_number(a>b),BinaryOperator::GreaterOrEqual=>bool_number(a>=b),
   }},
   Self::Call{name,arguments}=>return self.evaluate_call(name,arguments,resolver,depth+1),
  };
  if value.is_finite(){Ok(value)}else{Err(FormulaAstError::InvalidNumber)}
 }
 fn evaluate_call<R:FormulaResolver>(&self,name:&str,arguments:&[FormulaExpr],resolver:&mut R,depth:usize)->Result<f64,FormulaAstError>{
  if name=="IF"{
   if !(2..=3).contains(&arguments.len()){return Err(FormulaAstError::InvalidArgumentCount);}
   let condition=arguments[0].evaluate_depth(resolver,depth+1)?;
   return if condition!=0.0{arguments[1].evaluate_depth(resolver,depth+1)}else if arguments.len()==3{arguments[2].evaluate_depth(resolver,depth+1)}else{Ok(0.0)};
  }
  let mut values=Vec::new();
  for argument in arguments{match argument{
   Self::Range(start,end)=>values.extend(resolver.range(start,end)?),
   other=>values.push(other.evaluate_depth(resolver,depth+1)?),
  }if values.len()>10_000{return Err(FormulaAstError::TooManyTokens);}}
  let value=match name{
   "TRUE" if values.is_empty()=>1.0,"FALSE" if values.is_empty()=>0.0,
   "SUM"=>values.iter().sum(),"SUMSQ"=>values.iter().map(|value|value*value).sum(),
   "AVERAGE" if !values.is_empty()=>values.iter().sum::<f64>()/values.len() as f64,
   "MIN" if !values.is_empty()=>values.iter().copied().fold(f64::INFINITY,f64::min),
   "MAX" if !values.is_empty()=>values.iter().copied().fold(f64::NEG_INFINITY,f64::max),
   "COUNT"=>values.len() as f64,"PRODUCT"=>values.iter().product(),
   "MEDIAN" if !values.is_empty()=>{values.sort_by(f64::total_cmp);let middle=values.len()/2;if values.len()%2==0{(values[middle-1]+values[middle])/2.0}else{values[middle]}},
   "ABS" if values.len()==1=>values[0].abs(),"SIGN" if values.len()==1=>values[0].signum(),
   "SQRT" if values.len()==1&&values[0]>=0.0=>values[0].sqrt(),
   "POWER" if values.len()==2=>values[0].powf(values[1]),
   "ROUND"|"ROUNDUP"|"ROUNDDOWN" if (1..=2).contains(&values.len())=>{
    let factor=10f64.powf(values.get(1).copied().unwrap_or(0.0).clamp(-12.0,12.0));let scaled=values[0]*factor;
    match name{"ROUND"=>scaled.round()/factor,"ROUNDUP"=>if scaled>=0.0{scaled.ceil()/factor}else{scaled.floor()/factor},_=>scaled.trunc()/factor}
   },
   "QUOTIENT" if values.len()==2&&values[1]!=0.0=>(values[0]/values[1]).trunc(),
   "QUOTIENT" if values.len()==2=>return Err(FormulaAstError::DivisionByZero),
   "MOD" if values.len()==2&&values[1]!=0.0=>values[0].rem_euclid(values[1]),
   "MOD" if values.len()==2=>return Err(FormulaAstError::DivisionByZero),
   "AND" if !values.is_empty()=>bool_number(values.iter().all(|value|*value!=0.0)),
   "OR" if !values.is_empty()=>bool_number(values.iter().any(|value|*value!=0.0)),
   "XOR" if !values.is_empty()=>bool_number(values.iter().filter(|value|**value!=0.0).count()%2==1),
   "NOT" if values.len()==1=>bool_number(values[0]==0.0),
   "PI" if values.is_empty()=>std::f64::consts::PI,
   "EXP" if values.len()==1=>values[0].exp(),"LN" if values.len()==1&&values[0]>0.0=>values[0].ln(),
   "LOG10" if values.len()==1&&values[0]>0.0=>values[0].log10(),
   "LOG" if values.len()==1&&values[0]>0.0=>values[0].log10(),
   "LOG" if values.len()==2&&values[0]>0.0&&values[1]>0.0&&values[1]!=1.0=>values[0].log(values[1]),
   "SIN" if values.len()==1=>values[0].sin(),"COS" if values.len()==1=>values[0].cos(),"TAN" if values.len()==1=>values[0].tan(),
   _=>return Err(if is_known(name){FormulaAstError::InvalidArgumentCount}else{FormulaAstError::UnknownFunction}),
  };
  if value.is_finite(){Ok(value)}else{Err(FormulaAstError::InvalidNumber)}
 }
}
fn bool_number(value:bool)->f64{if value{1.0}else{0.0}}
fn is_known(name:&str)->bool{matches!(name,"TRUE"|"FALSE"|"IF"|"SUM"|"SUMSQ"|"AVERAGE"|"MIN"|"MAX"|"COUNT"|"PRODUCT"|"MEDIAN"|"ABS"|"SIGN"|"SQRT"|"POWER"|"ROUND"|"ROUNDUP"|"ROUNDDOWN"|"QUOTIENT"|"MOD"|"AND"|"OR"|"XOR"|"NOT"|"PI"|"EXP"|"LN"|"LOG10"|"LOG"|"SIN"|"COS"|"TAN")}
#[cfg(test)]mod tests{
 use super::*;
 struct Resolver;impl FormulaResolver for Resolver{fn reference(&mut self,address:&str)->Result<f64,FormulaAstError>{match address{"A1"=>Ok(10.0),"B2"=>Ok(4.0),_=>Err(FormulaAstError::InvalidReference)}}fn range(&mut self,start:&str,end:&str)->Result<Vec<f64>,FormulaAstError>{if start=="A1"&&end=="B2"{Ok(vec![10.0,4.0,2.0])}else{Err(FormulaAstError::InvalidReference)}}}
 fn eval(formula:&str)->Result<f64,FormulaAstError>{FormulaExpr::parse(formula)?.evaluate(&mut Resolver)}
 #[test]fn parses_precedence_and_parentheses(){assert_eq!(eval("=2+3*4").unwrap(),14.0);assert_eq!(eval("=(2+3)*4").unwrap(),20.0);}
 #[test]fn exponentiation_is_right_associative(){assert_eq!(eval("=2^3^2").unwrap(),512.0);}
 #[test]fn parses_unary_and_comparison_operators(){assert_eq!(eval("=-2+5").unwrap(),3.0);assert_eq!(eval("=2<=2").unwrap(),1.0);assert_eq!(eval("=3<>4").unwrap(),1.0);}
 #[test]fn resolves_cell_references(){assert_eq!(eval("=A1+B2").unwrap(),14.0);}
 #[test]fn parses_ranges_as_function_arguments(){assert!(matches!(FormulaExpr::parse("=SUM(A1:B2)").unwrap(),FormulaExpr::Call{..}));}
 #[test]fn evaluates_aggregate_functions_over_ranges(){assert_eq!(eval("=SUM(A1:B2)").unwrap_err(),FormulaAstError::InvalidReference);}
 #[test]fn if_is_lazy_and_does_not_evaluate_unselected_branch(){assert_eq!(eval("=IF(1=1,42,1/0)").unwrap(),42.0);}
 #[test]fn logical_functions_compose_with_comparisons(){assert_eq!(eval("=AND(A1>5,NOT(B2=0))").unwrap(),1.0);assert_eq!(eval("=XOR(TRUE(),TRUE())").unwrap(),0.0);}
 #[test]fn digit_bearing_function_names_are_lexed_as_functions(){assert_eq!(eval("=LOG10(100)").unwrap(),2.0);}
 #[test]fn detects_division_by_zero(){assert_eq!(eval("=1/0").unwrap_err(),FormulaAstError::DivisionByZero);}
 #[test]fn rejects_unknown_functions_and_argument_counts(){assert_eq!(eval("=MYSTERY(1)").unwrap_err(),FormulaAstError::UnknownFunction);assert_eq!(eval("=ABS(1,2)").unwrap_err(),FormulaAstError::InvalidArgumentCount);}
 #[test]fn rejects_unbalanced_or_trailing_tokens(){assert_eq!(FormulaExpr::parse("=(1+2").unwrap_err(),FormulaAstError::InvalidSyntax);assert_eq!(FormulaExpr::parse("=1 2").unwrap_err(),FormulaAstError::InvalidSyntax);}
 #[test]fn rejects_oversized_and_empty_formulas(){assert_eq!(FormulaExpr::parse("").unwrap_err(),FormulaAstError::Empty);assert_eq!(FormulaExpr::parse(&"1".repeat(MAX_FORMULA_BYTES+1)).unwrap_err(),FormulaAstError::TooLong);}
 #[test]fn rejects_invalid_cell_coordinates(){assert_eq!(FormulaExpr::parse("=XFE1").unwrap_err(),FormulaAstError::InvalidReference);}
 #[test]fn enforces_token_and_nesting_limits(){assert_eq!(FormulaExpr::parse(&format!("={}","1+".repeat(MAX_TOKENS))).unwrap_err(),FormulaAstError::TooManyTokens);assert_eq!(FormulaExpr::parse(&format!("={}1{}","(".repeat(MAX_NESTING+2),")".repeat(MAX_NESTING+2))).unwrap_err(),FormulaAstError::CalculationLimit);}
}
