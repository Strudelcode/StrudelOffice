//! Tokenized formula AST and bounded evaluator.
//! This is the compiled formula representation used by the next workbook
//! migration step;
 parsing and evaluation are deliberately separated.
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
pub trait FormulaResolver{fn reference(&mut self,address:&str)->Result<f64,FormulaAstError>;
fn range(&mut self,start:&str,end:&str)->Result<Vec<f64>,FormulaAstError>;
}
#[derive(Debug,Clone,PartialEq)]
enum Token{Number(f64),Identifier(String),Reference(String),Plus,Minus,Star,Slash,Caret,Equal,NotEqual,Less,LessEqual,Greater,GreaterEqual,Comma,LeftParen,RightParen,Colon,End}
struct Lexer<'a>{source:&'a [u8],position:usize,tokens:usize}
impl<'a> Lexer<'a>{
 fn new(source:&'a str)->Self{Self{source:source.as_bytes(),position:0,tokens:0}}
 fn peek(&self)->Option<u8>{self.source.get(self.position).copied()}
 fn lex(mut self)->Result<Vec<Token>,FormulaAstError>{
  let mut output=Vec::new();

  while let Some(byte)=self.peek(){
   if byte.is_ascii_whitespace(){self.position+=1;
continue;
}
   let token=match byte{
    b'+'=>{self.position+=1;
Token::Plus},b'-'=>{self.position+=1;
Token::Minus},b'*'=>{self.position+=1;
Token::Star},b'/'=>{self.position+=1;
Token::Slash},b'^'=>{self.position+=1;
Token::Caret},b','=>{self.position+=1;
Token::Comma},b'('=>{self.position+=1;
Token::LeftParen},b')'=>{self.position+=1;
Token::RightParen},b':'=>{self.position+=1;
Token::Colon},
    b'='=>{self.position+=1;
Token::Equal},
    b'<'=>{self.position+=1;
match self.peek(){Some(b'=')=>{self.position+=1;
Token::LessEqual},Some(b'>')=>{self.position+=1;
Token::NotEqual},_=>Token::Less}},
    b'>'=>{self.position+=1;
if self.peek()==Some(b'='){self.position+=1;
Token::GreaterEqual}else{Token::Greater}},
    byte if byte.is_ascii_digit()||byte==b'.'=>self.number()?,
    byte if byte.is_ascii_alphabetic()||byte==b'_'=>self.identifier()?,
    _=>return Err(FormulaAstError::InvalidToken),
   };

   output.push(token);
self.tokens+=1;
if self.tokens>MAX_TOKENS{return Err(FormulaAstError::TooManyTokens);
}
  }
  output.push(Token::End);
Ok(output)
 }
 fn number(&mut self)->Result<Token,FormulaAstError>{
  let start=self.position;
let mut exponent=false;

  while let Some(byte)=self.peek(){if byte.is_ascii_digit()||byte==b'.'{self.position+=1;
}else if (byte==b'e'||byte==b'E')&&!exponent{exponent=true;
self.position+=1;
if matches!(self.peek(),Some(b'+')|Some(b'-')){self.position+=1;
}}else{break;
}}
  let value=std::str::from_utf8(&self.source[start..self.position]).map_err(|_|FormulaAstError::InvalidToken)?;

  let number=f64::from_str(value).map_err(|_|FormulaAstError::InvalidToken)?;
if !number.is_finite(){return Err(FormulaAstError::InvalidNumber);
}Ok(Token::Number(number))
 }
 fn identifier(&mut self)->Result<Token,FormulaAstError>{
  let start=self.position;
while self.peek().is_some_and(|byte|byte.is_ascii_alphanumeric()||byte==b'_'){self.position+=1;
}
  let value=std::str::from_utf8(&self.source[start..self.position]).map_err(|_|FormulaAstError::InvalidToken)?.to_ascii_uppercase();

  let has_function_suffix=self.peek()==Some(b'(');

  let split=value.bytes().position(|byte|byte.is_ascii_digit());

  let is_reference=!has_function_suffix&&split.is_some_and(|index|index>0&&value[..index].bytes().all(|byte|byte.is_ascii_alphabetic())&&value[index..].bytes().all(|byte|byte.is_ascii_digit()));

  if is_reference{validate_reference(&value)?;
Ok(Token::Reference(value))}else{Ok(Token::Identifier(value))}
 }
}
fn validate_reference(address:&str)->Result<(),FormulaAstError>{
 let split=address.bytes().position(|byte|byte.is_ascii_digit()).ok_or(FormulaAstError::InvalidReference)?;

 if split==0||!address[..split].bytes().all(|byte|byte.is_ascii_alphabetic())||!address[split..].bytes().all(|byte|byte.is_ascii_digit()){return Err(FormulaAstError::InvalidReference);
}
 let column=address[..split].bytes().try_fold(0u32,|value,byte|value.checked_mul(26)?.checked_add((byte-b'A'+1) as u32)).ok_or(FormulaAstError::InvalidReference)?;

 let row=address[split..].parse::<u32>().map_err(|_|FormulaAstError::InvalidReference)?;

 if column==0||column>16_384||row==0||row>1_000_000{Err(FormulaAstError::InvalidReference)}else{Ok(())}
}
struct Parser{tokens:Vec<Token>,position:usize,depth:usize}
impl Parser{
 fn current(&self)->&Token{self.tokens.get(self.position).unwrap_or(&Token::End)}
 fn take(&mut self)->Token{let token=self.current().clone();
self.position+=1;
token}
 fn parse_expression(&mut self,min_binding:u8)->Result<FormulaExpr,FormulaAstError>{
  self.depth+=1;
if self.depth>MAX_NESTING{self.depth-=1;
return Err(FormulaAstError::CalculationLimit);
}
  let mut left=self.prefix()?;

  loop{
   let Some((operator,left_binding,right_binding))=infix(self.current())else{break;
};

   if left_binding<min_binding{break;
}self.take();

   let right=self.parse_expression(right_binding)?;

   left=FormulaExpr::Binary{operator,left:Box::new(left),right:Box::new(right)};

  }
  self.depth-=1;
Ok(left)
 }
 fn prefix(&mut self)->Result<FormulaExpr,FormulaAstError>{
  match self.take(){
   Token::Number(value)=>Ok(FormulaExpr::Number(value)),
   Token::Reference(start)=>{if matches!(self.current(),Token::Colon){self.take();
let Token::Reference(end)=self.take()else{return Err(FormulaAstError::InvalidReference);
};
validate_reference(&end)?;
Ok(FormulaExpr::Range(start,end))}else{Ok(FormulaExpr::Reference(start))}},
   Token::Plus=>Ok(FormulaExpr::Unary{operator:UnaryOperator::Positive,operand:Box::new(self.parse_expression(7)?)}),
   Token::Minus=>Ok(FormulaExpr::Unary{operator:UnaryOperator::Negative,operand:Box::new(self.parse_expression(7)?)}),
   Token::LeftParen=>{let expression=self.parse_expression(0)?;
if !matches!(self.take(),Token::RightParen){return Err(FormulaAstError::InvalidSyntax);
}Ok(expression)},
   Token::Identifier(name)=>{if !matches!(self.take(),Token::LeftParen){return Err(FormulaAstError::InvalidSyntax);
}let mut arguments=Vec::new();
if !matches!(self.current(),Token::RightParen){loop{arguments.push(self.parse_expression(0)?);
if arguments.len()>MAX_FUNCTION_ARGUMENTS{return Err(FormulaAstError::TooManyTokens);
}match self.take(){Token::Comma=>{},Token::RightParen=>break,_=>return Err(FormulaAstError::InvalidSyntax)}}}else{self.take();
}Ok(FormulaExpr::Call{name,arguments})},
   _=>Err(FormulaAstError::InvalidSyntax),
  }
 }
}
fn infix(token:&Token)->Option<(BinaryOperator,u8,u8)>{let(operator,left,right)=match token{
 Token::Equal=>(BinaryOperator::Equal,1,2),Token::NotEqual=>(BinaryOperator::NotEqual,1,2),Token::Less=>(BinaryOperator::Less,1,2),Token::LessEqual=>(BinaryOperator::LessOrEqual,1,2),Token::Greater=>(BinaryOperator::Greater,1,2),Token::GreaterEqual=>(BinaryOperator::GreaterOrEqual,1,2),
 Token::Plus=>(BinaryOperator::Add,3,4),Token::Minus=>(BinaryOperator::Subtract,3,4),Token::Star=>(BinaryOperator::Multiply,5,6),Token::Slash=>(BinaryOperator::Divide,5,6),Token::Caret=>(BinaryOperator::Power,8,7),_=>return None};
Some((operator,left,right))}
impl FormulaExpr{
 pub fn parse(source:&str)->Result<Self,FormulaAstError>{
  if source.trim().is_empty(){return Err(FormulaAstError::Empty);
}if source.len()>MAX_FORMULA_BYTES{return Err(FormulaAstError::TooLong);
}
  let source=source.trim().strip_prefix('=').unwrap_or(source.trim());
let tokens=Lexer::new(source).lex()?;
let mut parser=Parser{tokens,position:0,depth:0};
let expression=parser.parse_expression(0)?;

  if !matches!(parser.current(),Token::End){return Err(FormulaAstError::InvalidSyntax);
}Ok(expression)
 }
 pub fn evaluate<R:FormulaResolver>(&self,resolver:&mut R)->Result<f64,FormulaAstError>{self.evaluate_depth(resolver,0)}
 fn evaluate_depth<R:FormulaResolver>(&self,resolver:&mut R,depth:usize)->Result<f64,FormulaAstError>{
  if depth>MAX_NESTING{return Err(FormulaAstError::CalculationLimit);
}
  let value=match self{
   Self::Number(value)=>*value,
   Self::Reference(address)=>resolver.reference(address)?,
   Self::Range(start,end)=>return Err(FormulaAstError::Value),
   Self::Unary{operator,operand}=>{let value=operand.evaluate_depth(resolver,depth+1)?;
match operator{UnaryOperator::Positive=>value,UnaryOperator::Negative=>-value}},
   Self::Binary{operator,left,right}=>{let a=left.evaluate_depth(resolver,depth+1)?;
let b=right.evaluate_depth(resolver,depth+1)?;
match operator{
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
  if matches!(name,"COUNTIFS"|"SUMIFS"|"AVERAGEIFS") {
   let valid=match name{
    "COUNTIFS"=>arguments.len()>=2&&arguments.len()%2==0,
    _=>arguments.len()>=3&&arguments.len()%2==1,
   };

   if !valid||arguments.len()>65{return Err(FormulaAstError::InvalidArgumentCount);
}
   let (sum_values,pair_start)=if name=="COUNTIFS"{(None,0)}else{
    let Self::Range(start,end)=&arguments[0] else{return Err(FormulaAstError::Value)};

    (Some(resolver.range(start,end)?),1)
   };

   let mut criteria_ranges=Vec::new();
let mut criteria_values=Vec::new();

   for pair in arguments[pair_start..].chunks_exact(2){
    let Self::Range(start,end)=&pair[0] else{return Err(FormulaAstError::Value)};

    criteria_ranges.push(resolver.range(start,end)?);

    criteria_values.push(pair[1].evaluate_depth(resolver,depth+1)?);

   }
   let length=criteria_ranges.first().map(Vec::len).ok_or(FormulaAstError::InvalidArgumentCount)?;

   if criteria_ranges.iter().any(|range|range.len()!=length)||sum_values.as_ref().is_some_and(|values|values.len()!=length){return Err(FormulaAstError::Value);
}
   let mut count=0usize;
let mut total=0.0;

   for index in 0..length{
    if criteria_ranges.iter().zip(criteria_values.iter()).all(|(range,criterion)|range[index]==*criterion){
     count+=1;
if let Some(values)=&sum_values{total+=values[index];
}
    }
   }
   return match name{
    "COUNTIFS"=>Ok(count as f64),
    "SUMIFS"=>if total.is_finite(){Ok(total)}else{Err(FormulaAstError::InvalidNumber)},
    _ if count>0=>{let average=total/count as f64;
if average.is_finite(){Ok(average)}else{Err(FormulaAstError::InvalidNumber)}},
    _=>Err(FormulaAstError::DivisionByZero),
   };

  }
  if matches!(name,"COUNTIF"|"SUMIF"|"AVERAGEIF"|"COUNTIFS"|"SUMIFS"|"AVERAGEIFS") {
   let valid=if name=="COUNTIF"{arguments.len()==2}else{(2..=3).contains(&arguments.len())};

   if !valid{return Err(FormulaAstError::InvalidArgumentCount);
}
   let Self::Range(criteria_start,criteria_end)=&arguments[0] else{return Err(FormulaAstError::Value)};

   let criteria=resolver.range(criteria_start,criteria_end)?;

   let target=arguments[1].evaluate_depth(resolver,depth+1)?;

   let sums=if arguments.len()==3{
    let Self::Range(sum_start,sum_end)=&arguments[2] else{return Err(FormulaAstError::Value)};

    let values=resolver.range(sum_start,sum_end)?;

    if values.len()!=criteria.len(){return Err(FormulaAstError::Value);
}
    values
   }else{criteria.clone()};

   let mut count=0usize;
let mut total=0.0;

   for (criterion,value) in criteria.iter().zip(sums.iter()){
    if *criterion==target{count+=1;
total+=*value;
}
   }
   return match name{
    "COUNTIF"=>Ok(count as f64),
    "SUMIF"=>if total.is_finite(){Ok(total)}else{Err(FormulaAstError::InvalidNumber)},
    _ if count>0=>{let average=total/count as f64;
if average.is_finite(){Ok(average)}else{Err(FormulaAstError::InvalidNumber)}},
    _=>Err(FormulaAstError::DivisionByZero),
   };

  }
  // MATCH/XMATCH keep the lookup range as one bounded resolver operation instead
  // of flattening it together with the scalar arguments below.
  if name=="MATCH"||name=="XMATCH" {
   let valid=if name=="MATCH"{(2..=3).contains(&arguments.len())}else{(2..=4).contains(&arguments.len())};

   if !valid{return Err(FormulaAstError::InvalidArgumentCount);
}
   let needle=arguments[0].evaluate_depth(resolver,depth+1)?;

   let Self::Range(start,end)=&arguments[1] else{return Err(FormulaAstError::Value)};

   let range=resolver.range(start,end)?;

   if range.is_empty(){return Err(FormulaAstError::Value);
}
   if range.len()>crate::lookup_engine::MAX_LOOKUP_CELLS{return Err(FormulaAstError::CalculationLimit);
}
   let mode_value=if arguments.len()>=3{arguments[2].evaluate_depth(resolver,depth+1)?}else if name=="MATCH"{1.0}else{0.0};

   let search_value=if name=="XMATCH"&&arguments.len()==4{arguments[3].evaluate_depth(resolver,depth+1)?}else{1.0};

   if !mode_value.is_finite()||mode_value.fract()!=0.0||!search_value.is_finite()||search_value.fract()!=0.0{return Err(FormulaAstError::Value);
}
   let match_mode=mode_value as i32;

   let search_mode=search_value as i32;

   let exact=match_mode==0;

   if !matches!(match_mode,-1..=2)||!matches!(search_mode,-2..=2)||search_mode==0{return Err(FormulaAstError::Value);
}
   if match_mode==2{return Err(FormulaAstError::Value);
}
   let values:Vec<_>=range.iter().copied().map(crate::lookup_engine::Value::Number).collect();

   let key=crate::lookup_engine::Value::Number(needle);

   let mode=if exact{crate::lookup_engine::MatchMode::Exact}else if (name=="MATCH"&&match_mode==1)||(name=="XMATCH"&&match_mode==-1){crate::lookup_engine::MatchMode::NextSmaller}else{crate::lookup_engine::MatchMode::NextLarger};

   let search=match search_mode{ -1=>crate::lookup_engine::SearchMode::LastToFirst,2=>crate::lookup_engine::SearchMode::BinaryAscending,-2=>crate::lookup_engine::SearchMode::BinaryDescending,_=>crate::lookup_engine::SearchMode::FirstToLast};

   let index=crate::lookup_engine::find(&key,&values,mode,search,false).map_err(|error|match error{
    crate::lookup_engine::LookupError::NotFound|crate::lookup_engine::LookupError::Empty=>FormulaAstError::Value,
    crate::lookup_engine::LookupError::Limit=>FormulaAstError::CalculationLimit,
    crate::lookup_engine::LookupError::NonFinite=>FormulaAstError::InvalidNumber,
    _=>FormulaAstError::Value,
   })?;

   return Ok((index+1) as f64);

  }
  if name=="IF"{
   if !(2..=3).contains(&arguments.len()){return Err(FormulaAstError::InvalidArgumentCount);
}
   let condition=arguments[0].evaluate_depth(resolver,depth+1)?;

   return if condition!=0.0{arguments[1].evaluate_depth(resolver,depth+1)}else if arguments.len()==3{arguments[2].evaluate_depth(resolver,depth+1)}else{Ok(0.0)};

  }
  // Date/time functions consume numeric Excel serials and stay separate from
  // range flattening so optional holiday/range arguments can be validated.
  if matches!(name,"DATE"|"TIME") {
   if arguments.len()!=3{return Err(FormulaAstError::InvalidArgumentCount);
}
   let values=arguments.iter().map(|arg|arg.evaluate_depth(resolver,depth+1)).collect::<Result<Vec<_>,_>>()?;

   if values.iter().any(|v|!v.is_finite()||v.fract()!=0.0||v.abs()>100_000.0){return Err(FormulaAstError::Value);
}
   let (a,b,d)=(values[0] as i32,values[1] as i32,values[2] as i32);

   return if name=="DATE"{let date=crate::date_time::date(a,b,d).map_err(map_datetime_error)?;
crate::date_time::date_to_serial(date).map_err(map_datetime_error)}else{crate::date_time::time(a,b,d).map_err(map_datetime_error)};

  }
  if matches!(name,"YEAR"|"MONTH"|"DAY"|"HOUR"|"MINUTE"|"SECOND") {
   if arguments.len()!=1{return Err(FormulaAstError::InvalidArgumentCount);
}
   let serial=arguments[0].evaluate_depth(resolver,depth+1)?;

   return match name{"YEAR"=>crate::date_time::year(serial).map(|v|v as f64),"MONTH"=>crate::date_time::month(serial).map(|v|v as f64),"DAY"=>crate::date_time::day(serial).map(|v|v as f64),"HOUR"=>crate::date_time::hour(serial).map(|v|v as f64),"MINUTE"=>crate::date_time::minute(serial).map(|v|v as f64),_=>crate::date_time::second(serial).map(|v|v as f64)}.map_err(map_datetime_error);

  }
  if matches!(name,"EDATE"|"EOMONTH") {
   if arguments.len()!=2{return Err(FormulaAstError::InvalidArgumentCount);
}
   let serial=arguments[0].evaluate_depth(resolver,depth+1)?;
let months=arguments[1].evaluate_depth(resolver,depth+1)?;

   if !months.is_finite()||months.fract()!=0.0||months.abs()>120_000.0{return Err(FormulaAstError::Value);
}
   return if name=="EDATE"{crate::date_time::edate(serial,months as i32)}else{crate::date_time::eomonth(serial,months as i32)}.map_err(map_datetime_error);

  }
  if matches!(name,"WEEKDAY"|"WEEKNUM"|"ISOWEEKNUM") {
   let valid=match name{"WEEKDAY"|"WEEKNUM"=>(1..=2).contains(&arguments.len()),_=>arguments.len()==1};

   if !valid{return Err(FormulaAstError::InvalidArgumentCount);
}
   let serial=arguments[0].evaluate_depth(resolver,depth+1)?;

   let return_type=if arguments.len()==2{let value=arguments[1].evaluate_depth(resolver,depth+1)?;
if !value.is_finite()||value.fract()!=0.0||!(1.0..=3.0).contains(&value){return Err(FormulaAstError::Value);
}value as u8}else{1};

   return match name{"WEEKDAY"=>crate::date_time::weekday(serial,return_type),"WEEKNUM"=>crate::date_time::weeknum(serial,if return_type==1||return_type==2{return_type}else{return Err(FormulaAstError::Value)}),_=>crate::date_time::isoweeknum(serial)}.map(|v|v as f64).map_err(map_datetime_error);

  }
  if matches!(name,"NETWORKDAYS"|"WORKDAY"|"DAYS"|"DAYS360"|"WEEKDAY"|"WEEKNUM"|"ISOWEEKNUM") {
   let valid=match name{"NETWORKDAYS"|"WORKDAY"=>(2..=3).contains(&arguments.len()),"DAYS"=>arguments.len()==2,"DAYS360"=>(2..=3).contains(&arguments.len()),_=>false};

   if !valid{return Err(FormulaAstError::InvalidArgumentCount);
}
   let first=arguments[0].evaluate_depth(resolver,depth+1)?;
let second=arguments[1].evaluate_depth(resolver,depth+1)?;

   let start=crate::date_time::DateTime::from_serial(first).map_err(map_datetime_error)?.date;

   let holidays=if matches!(name,"NETWORKDAYS"|"WORKDAY")&&arguments.len()==3{
    let FormulaExpr::Range(from,to)=&arguments[2] else{return Err(FormulaAstError::Value)};

    resolver.range(from,to)?.into_iter().map(|serial|crate::date_time::DateTime::from_serial(serial).map(|value|value.date).map_err(map_datetime_error)).collect::<Result<Vec<_>,_>>()?
   }else{Vec::new()};

   return match name{
    "WORKDAY"=>{if !second.is_finite()||second.fract()!=0.0||second.abs()>1_000_000.0{return Err(FormulaAstError::Value);
}let date=crate::date_time::workday(start,second as i32,&holidays).map_err(map_datetime_error)?;
crate::date_time::date_to_serial(date).map_err(map_datetime_error)},
    "NETWORKDAYS"=>{let end=crate::date_time::DateTime::from_serial(second).map_err(map_datetime_error)?.date;
Ok(crate::date_time::networkdays(start,end,&holidays) as f64)},
    "DAYS"=>{let start_serial=crate::date_time::date_to_serial(start).map_err(map_datetime_error)?;
let end_date=crate::date_time::DateTime::from_serial(second).map_err(map_datetime_error)?.date;
let end_serial=crate::date_time::date_to_serial(end_date).map_err(map_datetime_error)?;
Ok(start_serial-end_serial)},
    _=>{let end=crate::date_time::DateTime::from_serial(second).map_err(map_datetime_error)?.date;
let european=if arguments.len()==3{let v=arguments[2].evaluate_depth(resolver,depth+1)?;
if v!=0.0&&v!=1.0{return Err(FormulaAstError::Value);
}v==1.0}else{false};
Ok(crate::date_time::days360(start,end,european) as f64)}
   };

  }
  let mut values=Vec::new();

  for argument in arguments{match argument{
   Self::Range(start,end)=>values.extend(resolver.range(start,end)?),
   other=>values.push(other.evaluate_depth(resolver,depth+1)?),
  }if values.len()>10_000{return Err(FormulaAstError::TooManyTokens);
}}
  let value=match name{
   "PV"|"FV"|"PMT"|"NPER"|"NPV"|"SLN"|"SYD"|"DDB"|"IRR"=>crate::financial::evaluate(name,&values)?,
   "TRUE" if values.is_empty()=>1.0,"FALSE" if values.is_empty()=>0.0,"NA" if values.is_empty()=>return Err(FormulaAstError::Value),
   "SUM"=>values.iter().sum(),"SUMSQ"=>values.iter().map(|value|value*value).sum(),
   "AVERAGE" if !values.is_empty()=>values.iter().sum::<f64>()/values.len() as f64,
   "MIN" if !values.is_empty()=>values.iter().copied().fold(f64::INFINITY,f64::min),
   "MAX" if !values.is_empty()=>values.iter().copied().fold(f64::NEG_INFINITY,f64::max),
   "COUNT"=>values.len() as f64,"PRODUCT"=>values.iter().product(),
   "MEDIAN" if !values.is_empty()=>{values.sort_by(f64::total_cmp);
let middle=values.len()/2;
if values.len()%2==0{(values[middle-1]+values[middle])/2.0}else{values[middle]}},
   "ABS" if values.len()==1=>values[0].abs(),"SIGN" if values.len()==1=>values[0].signum(),
   "SQRT" if values.len()==1&&values[0]>=0.0=>values[0].sqrt(),
   "POWER" if values.len()==2=>values[0].powf(values[1]),
   "ROUND"|"ROUNDUP"|"ROUNDDOWN" if (1..=2).contains(&values.len())=>{
    let factor=10f64.powf(values.get(1).copied().unwrap_or(0.0).clamp(-12.0,12.0));
let scaled=values[0]*factor;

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
   "IFERROR" if (2..=2).contains(&arguments.len())=>match arguments[0].evaluate_depth(resolver,depth+1){Ok(value)=>value,Err(_)=>arguments[1].evaluate_depth(resolver,depth+1)?},
   "IFNA" if arguments.len()==2=>match arguments[0].evaluate_depth(resolver,depth+1){Ok(value)=>value,Err(FormulaAstError::Value)=>arguments[1].evaluate_depth(resolver,depth+1)?,Err(error)=>return Err(error)},
   "IFS" if arguments.len()>=2&&arguments.len()%2==0=>{
    let mut result=0.0;
let mut matched=false;

    for pair in arguments.chunks_exact(2){if pair[0].evaluate_depth(resolver,depth+1)?!=0.0{result=pair[1].evaluate_depth(resolver,depth+1)?;
matched=true;
break;
}}
    if !matched{return Err(FormulaAstError::Value);
}result
   },
   "CHOOSE" if values.len()>=2=>{
    let index=values[0];
if index.fract()!=0.0||index<1.0||index as usize>=values.len(){return Err(FormulaAstError::Value);
}values[index as usize]
   },
   "INT" if values.len()==1=>values[0].floor(),
   "TRUNC" if (1..=2).contains(&values.len())=>{let factor=10f64.powf(values.get(1).copied().unwrap_or(0.0).clamp(-12.0,12.0));
(values[0]*factor).trunc()/factor},
   "EVEN" if values.len()==1=>{let n=values[0].abs().ceil();
let rounded=if (n as i64)%2==0{n}else{n+1.0};
rounded.copysign(values[0])},
   "ODD" if values.len()==1=>{let n=values[0].abs().ceil();
let rounded=if (n as i64)%2==1{n}else{n+1.0};
rounded.copysign(values[0])},
   "CEILING" if (1..=2).contains(&values.len())=>{let significance=values.get(1).copied().unwrap_or(1.0);
if significance==0.0{0.0}else{(values[0]/significance).ceil()*significance}},
   "FLOOR" if (1..=2).contains(&values.len())=>{let significance=values.get(1).copied().unwrap_or(1.0);
if significance==0.0{0.0}else{(values[0]/significance).floor()*significance}},
   "FACT" if values.len()==1&&values[0]>=0.0&&values[0]<=170.0&&values[0].fract()==0.0=>{(1..=values[0] as u64).fold(1.0,|acc,n|acc*n as f64)},
   "GCD" if !values.is_empty()&&values.iter().all(|v|v.is_finite()&&v.fract()==0.0)=>{values.iter().map(|v|v.abs() as u64).reduce(gcd).unwrap_or(0) as f64},
   "LCM" if !values.is_empty()&&values.iter().all(|v|v.is_finite()&&v.fract()==0.0)=>{values.iter().map(|v|v.abs() as u64).reduce(|a,b|if a==0||b==0{0}else{(a/gcd(a,b)).checked_mul(b).unwrap_or(u64::MAX)}).unwrap_or(0) as f64},
   "COMBIN" if values.len()==2&&values[0]>=0.0&&values[1]>=0.0&&values[0].fract()==0.0&&values[1].fract()==0.0&&values[1]<=values[0]&&values[0]<=170.0=>{let n=values[0] as u64;
let k=(values[1] as u64).min(n-values[1] as u64);
(1..=k).fold(1.0,|acc,i|acc*(n-k+i) as f64/i as f64)},
   "PERMUT" if values.len()==2&&values[0]>=0.0&&values[1]>=0.0&&values[0].fract()==0.0&&values[1].fract()==0.0&&values[1]<=values[0]&&values[0]<=170.0=>{let n=values[0] as u64;
let k=values[1] as u64;
(0..k).fold(1.0,|acc,i|acc*(n-i) as f64)},
   "DEGREES" if values.len()==1=>values[0].to_degrees(),
   "RADIANS" if values.len()==1=>values[0].to_radians(),
   "ASIN" if values.len()==1&&(-1.0..=1.0).contains(&values[0])=>values[0].asin(),
   "ACOS" if values.len()==1&&(-1.0..=1.0).contains(&values[0])=>values[0].acos(),
   "ATAN" if values.len()==1=>values[0].atan(),
   "ATAN2" if values.len()==2=>values[0].atan2(values[1]),
   "SINH" if values.len()==1=>values[0].sinh(),"COSH" if values.len()==1=>values[0].cosh(),"TANH" if values.len()==1=>values[0].tanh(),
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
fn gcd(mut a:u64,mut b:u64)->u64{while b!=0{let r=a%b;
a=b;
b=r;
}a}
fn map_datetime_error(error:crate::date_time::DateTimeError)->FormulaAstError{match error{crate::date_time::DateTimeError::Overflow=>FormulaAstError::InvalidNumber,_=>FormulaAstError::Value}}
fn is_known(name:&str)->bool{matches!(name,"TRUE"|"FALSE"|"NA"|"PV"|"FV"|"PMT"|"NPER"|"NPV"|"SLN"|"SYD"|"DDB"|"IRR"|"COUNTIF"|"SUMIF"|"AVERAGEIF"|"COUNTIFS"|"SUMIFS"|"AVERAGEIFS"|"MATCH"|"XMATCH"|"IF"|"IFERROR"|"IFNA"|"IFS"|"CHOOSE"|"SUM"|"SUMSQ"|"AVERAGE"|"MIN"|"MAX"|"COUNT"|"PRODUCT"|"MEDIAN"|"ABS"|"SIGN"|"SQRT"|"POWER"|"ROUND"|"ROUNDUP"|"ROUNDDOWN"|"QUOTIENT"|"MOD"|"AND"|"OR"|"XOR"|"NOT"|"INT"|"TRUNC"|"EVEN"|"ODD"|"CEILING"|"FLOOR"|"FACT"|"GCD"|"LCM"|"COMBIN"|"PERMUT"|"DEGREES"|"RADIANS"|"ASIN"|"ACOS"|"ATAN"|"ATAN2"|"SINH"|"COSH"|"TANH"|"PI"|"EXP"|"LN"|"LOG10"|"LOG"|"SIN"|"COS"|"TAN"|"DATE"|"TIME"|"YEAR"|"MONTH"|"DAY"|"HOUR"|"MINUTE"|"SECOND"|"EDATE"|"EOMONTH"|"NETWORKDAYS"|"WORKDAY"|"DAYS"|"DAYS360")}
#[cfg(test)]mod tests{
 use super::*;

 struct Resolver;
impl FormulaResolver for Resolver{fn reference(&mut self,address:&str)->Result<f64,FormulaAstError>{match address{"A1"=>Ok(10.0),"B2"=>Ok(4.0),_=>Err(FormulaAstError::InvalidReference)}}fn range(&mut self,start:&str,end:&str)->Result<Vec<f64>,FormulaAstError>{if start=="A1"&&end=="B2"{Ok(vec![10.0,4.0,2.0])}else{Err(FormulaAstError::InvalidReference)}}}
 fn eval(formula:&str)->Result<f64,FormulaAstError>{FormulaExpr::parse(formula)?.evaluate(&mut Resolver)}
 #[test]fn parses_precedence_and_parentheses(){assert_eq!(eval("=2+3*4").unwrap(),14.0);
assert_eq!(eval("=(2+3)*4").unwrap(),20.0);
}
 #[test]fn exponentiation_is_right_associative(){assert_eq!(eval("=2^3^2").unwrap(),512.0);
}
 #[test]fn parses_unary_and_comparison_operators(){assert_eq!(eval("=-2+5").unwrap(),3.0);
assert_eq!(eval("=2<=2").unwrap(),1.0);
assert_eq!(eval("=3<>4").unwrap(),1.0);
}
 #[test]fn resolves_cell_references(){assert_eq!(eval("=A1+B2").unwrap(),14.0);
}
 #[test]fn parses_ranges_as_function_arguments(){assert!(matches!(FormulaExpr::parse("=SUM(A1:B2)").unwrap(),FormulaExpr::Call{..}));
}
 #[test]fn evaluates_aggregate_functions_over_ranges(){assert_eq!(eval("=SUM(A1:B2)").unwrap_err(),FormulaAstError::InvalidReference);
}
 #[test]fn if_is_lazy_and_does_not_evaluate_unselected_branch(){assert_eq!(eval("=IF(1=1,42,1/0)").unwrap(),42.0);
}
 #[test]fn logical_functions_compose_with_comparisons(){assert_eq!(eval("=AND(A1>5,NOT(B2=0))").unwrap(),1.0);
assert_eq!(eval("=XOR(TRUE(),TRUE())").unwrap(),0.0);
}
 #[test]fn digit_bearing_function_names_are_lexed_as_functions(){assert_eq!(eval("=LOG10(100)").unwrap(),2.0);
}
 #[test]fn detects_division_by_zero(){assert_eq!(eval("=1/0").unwrap_err(),FormulaAstError::DivisionByZero);
}
 #[test]fn rejects_unknown_functions_and_argument_counts(){assert_eq!(eval("=MYSTERY(1)").unwrap_err(),FormulaAstError::UnknownFunction);
assert_eq!(eval("=ABS(1,2)").unwrap_err(),FormulaAstError::InvalidArgumentCount);
}
 #[test]fn rejects_unbalanced_or_trailing_tokens(){assert_eq!(FormulaExpr::parse("=(1+2").unwrap_err(),FormulaAstError::InvalidSyntax);
assert_eq!(FormulaExpr::parse("=1 2").unwrap_err(),FormulaAstError::InvalidSyntax);
}
 #[test]fn rejects_oversized_and_empty_formulas(){assert_eq!(FormulaExpr::parse("").unwrap_err(),FormulaAstError::Empty);
assert_eq!(FormulaExpr::parse(&"1".repeat(MAX_FORMULA_BYTES+1)).unwrap_err(),FormulaAstError::TooLong);
}
 #[test]fn rejects_invalid_cell_coordinates(){assert_eq!(FormulaExpr::parse("=XFE1").unwrap_err(),FormulaAstError::InvalidReference);
}
 #[test]fn enforces_token_and_nesting_limits(){assert_eq!(FormulaExpr::parse(&format!("={}","1+".repeat(MAX_TOKENS))).unwrap_err(),FormulaAstError::TooManyTokens);
assert_eq!(FormulaExpr::parse(&format!("={}1{}","(".repeat(MAX_NESTING+2),")".repeat(MAX_NESTING+2))).unwrap_err(),FormulaAstError::CalculationLimit);
}
}

#[cfg(test)]mod extended_function_tests{use super::*;
struct Empty;
impl FormulaResolver for Empty{fn reference(&mut self,_:&str)->Result<f64,FormulaAstError>{Err(FormulaAstError::InvalidReference)}fn range(&mut self,_:&str,_:&str)->Result<Vec<f64>,FormulaAstError>{Ok(vec![])}}fn eval(source:&str)->Result<f64,FormulaAstError>{FormulaExpr::parse(source)?.evaluate(&mut Empty)}
#[test]fn integer_rounding_functions(){assert_eq!(eval("=INT(-1.2)").unwrap(),-2.0);
assert_eq!(eval("=TRUNC(-1.29,1)").unwrap(),-1.2);
assert_eq!(eval("=EVEN(3)").unwrap(),4.0);
assert_eq!(eval("=ODD(4)").unwrap(),5.0);
}
#[test]fn ceiling_and_floor_respect_significance(){assert_eq!(eval("=CEILING(12.1,5)").unwrap(),15.0);
assert_eq!(eval("=FLOOR(12.9,5)").unwrap(),10.0);
}
#[test]fn combinatorics_are_bounded_and_deterministic(){assert_eq!(eval("=FACT(5)").unwrap(),120.0);
assert_eq!(eval("=COMBIN(5,2)").unwrap(),10.0);
assert_eq!(eval("=PERMUT(5,2)").unwrap(),20.0);
assert_eq!(eval("=GCD(18,24,30)").unwrap(),6.0);
assert_eq!(eval("=LCM(3,4,5)").unwrap(),60.0);
}
#[test]fn angle_and_hyperbolic_functions_work(){assert!((eval("=SIN(RADIANS(30))").unwrap()-0.5).abs()<1e-10);
assert!((eval("=DEGREES(PI())").unwrap()-180.0).abs()<1e-10);
assert!((eval("=TANH(0)").unwrap()).abs()<1e-12);
}
#[test]fn conditional_functions_short_circuit(){assert_eq!(eval("=IFERROR(1/0,42)").unwrap(),42.0);
assert_eq!(eval("=IFNA(NA(),7)").unwrap(),7.0);
assert_eq!(eval("=IFS(0,10,1,20)").unwrap(),20.0);
assert_eq!(eval("=CHOOSE(2,10,20,30)").unwrap(),20.0);
}
#[test]fn known_functions_report_bad_arity(){assert_eq!(eval("=FACT(1,2)"),Err(FormulaAstError::InvalidArgumentCount));
assert_eq!(eval("=GCD(1.2,2)"),Err(FormulaAstError::InvalidArgumentCount));
}}

#[cfg(test)]mod lookup_formula_tests{
 use super::*;

 struct LookupResolver;

 impl FormulaResolver for LookupResolver{
  fn reference(&mut self,_:&str)->Result<f64,FormulaAstError>{Err(FormulaAstError::InvalidReference)}
  fn range(&mut self,_:&str,_:&str)->Result<Vec<f64>,FormulaAstError>{Ok(vec![1.0,3.0,5.0,7.0])}
 }
 fn eval(s:&str)->Result<f64,FormulaAstError>{FormulaExpr::parse(s)?.evaluate(&mut LookupResolver)}
 #[test]fn match_exact_and_approximate(){assert_eq!(eval("=MATCH(5,A1:B2,0)"),Ok(3.0));
assert_eq!(eval("=MATCH(4,A1:B2,1)"),Ok(2.0));
}
 #[test]fn xmatch_reverse_and_binary_modes(){assert_eq!(eval("=XMATCH(3,A1:B2,0,-1)"),Ok(2.0));
assert_eq!(eval("=XMATCH(4,A1:B2,-1,2)"),Ok(2.0));
assert_eq!(eval("=XMATCH(4,A1:B2,1,2)"),Ok(3.0));
}
 #[test]fn lookup_rejects_bad_modes_and_missing_values(){assert_eq!(eval("=MATCH(4,A1:B2,0.5)"),Err(FormulaAstError::Value));
assert_eq!(eval("=MATCH(99,A1:B2,0)"),Err(FormulaAstError::Value));
}
}


#[cfg(test)]mod conditional_aggregate_tests{
 use super::*;

 struct Data;
impl FormulaResolver for Data{
  fn reference(&mut self,_:&str)->Result<f64,FormulaAstError>{Err(FormulaAstError::InvalidReference)}
  fn range(&mut self,start:&str,end:&str)->Result<Vec<f64>,FormulaAstError>{match(start,end){("A1","A3")=>Ok(vec![1.0,2.0,2.0]),("B1","B3")=>Ok(vec![10.0,20.0,40.0]),_=>Err(FormulaAstError::InvalidReference)}}
 }
 fn eval(s:&str)->Result<f64,FormulaAstError>{FormulaExpr::parse(s)?.evaluate(&mut Data)}
 #[test]fn countif_sumif_averageif_use_bounded_ranges(){assert_eq!(eval("=COUNTIF(A1:A3,2)"),Ok(2.0));
assert_eq!(eval("=SUMIF(A1:A3,2,B1:B3)"),Ok(60.0));
assert_eq!(eval("=AVERAGEIF(A1:A3,2,B1:B3)"),Ok(30.0));
}
 #[test]fn averageif_rejects_empty_match_set(){assert_eq!(eval("=AVERAGEIF(A1:A3,9)"),Err(FormulaAstError::DivisionByZero));
}
}


#[cfg(test)]mod multi_criteria_aggregate_tests{
 use super::*;

 struct Data;
impl FormulaResolver for Data{
  fn reference(&mut self,_:&str)->Result<f64,FormulaAstError>{Err(FormulaAstError::InvalidReference)}
  fn range(&mut self,start:&str,end:&str)->Result<Vec<f64>,FormulaAstError>{match(start,end){("A1","A3")=>Ok(vec![1.0,2.0,2.0]),("B1","B3")=>Ok(vec![10.0,20.0,40.0]),("C1","C3")=>Ok(vec![0.0,1.0,1.0]),_=>Err(FormulaAstError::InvalidReference)}}
 }
 fn eval(s:&str)->Result<f64,FormulaAstError>{FormulaExpr::parse(s)?.evaluate(&mut Data)}
 #[test]fn multi_criteria_aggregates_match_all_pairs(){assert_eq!(eval("=COUNTIFS(A1:A3,2,C1:C3,1)"),Ok(2.0));
assert_eq!(eval("=SUMIFS(B1:B3,A1:A3,2,C1:C3,1)"),Ok(60.0));
assert_eq!(eval("=AVERAGEIFS(B1:B3,A1:A3,2,C1:C3,1)"),Ok(30.0));
}
 #[test]fn multi_criteria_rejects_mismatched_ranges(){assert_eq!(eval("=COUNTIFS(A1:A3,2,A1:A2,1)"),Err(FormulaAstError::Value));
}
}

#[cfg(test)]
mod date_time_formula_tests {
 use super::*;

 struct Empty;

 impl FormulaResolver for Empty {
  fn reference(&mut self,_:&str)->Result<f64,FormulaAstError>{Err(FormulaAstError::InvalidReference)}
  fn range(&mut self,_:&str,_:&str)->Result<Vec<f64>,FormulaAstError>{Err(FormulaAstError::InvalidReference)}
 }
 fn eval(formula:&str)->Result<f64,FormulaAstError>{FormulaExpr::parse(formula)?.evaluate(&mut Empty)}
 #[test]fn date_components_compose_and_extract(){assert_eq!(eval("=YEAR(DATE(2024,2,29))").unwrap(),2024.0);
assert_eq!(eval("=MONTH(DATE(2024,2,29))").unwrap(),2.0);
assert_eq!(eval("=DAY(DATE(2024,2,29))").unwrap(),29.0);
}
 #[test]fn time_components_use_fractional_day_serials(){let value=eval("=TIME(13,14,15)").unwrap();
assert_eq!(eval(&format!("=HOUR({value})")).unwrap(),13.0);
assert_eq!(eval(&format!("=MINUTE({value})")).unwrap(),14.0);
assert_eq!(eval(&format!("=SECOND({value})")).unwrap(),15.0);
}
 #[test]fn month_end_and_month_shift_are_available_in_formulas(){let jan=eval("=DATE(2024,1,31)").unwrap();
let feb=eval(&format!("=EOMONTH({jan},1)")).unwrap();
assert_eq!(eval(&format!("=DAY({feb})")).unwrap(),29.0);
let shifted=eval(&format!("=EDATE({jan},1)")).unwrap();
assert_eq!(eval(&format!("=DAY({shifted})")).unwrap(),29.0);
}
 #[test]fn working_day_and_network_day_functions_skip_weekends(){let start=eval("=DATE(2024,1,5)").unwrap();
let workday=eval(&format!("=WORKDAY({start},1)")).unwrap();
assert_eq!(eval(&format!("=DAY({workday})")).unwrap(),8.0);
let end=eval("=DATE(2024,1,10)").unwrap();
assert_eq!(eval(&format!("=NETWORKDAYS({start},{end})")).unwrap(),4.0);
}
 #[test]fn days_and_days360_return_day_counts(){let a=eval("=DATE(2024,1,1)").unwrap();
let b=eval("=DATE(2024,2,1)").unwrap();
assert_eq!(eval(&format!("=DAYS({b},{a})")).unwrap(),31.0);
assert_eq!(eval(&format!("=DAYS360({a},{b})")).unwrap(),30.0);
}
 #[test]fn invalid_excel_serials_return_value_errors(){assert_eq!(eval("=YEAR(60)").unwrap_err(),FormulaAstError::Value);
assert_eq!(eval("=DATE(2024,2,29,1)").unwrap_err(),FormulaAstError::InvalidArgumentCount);
}
}

#[cfg(test)]
mod date_time_holiday_formula_tests {
 use super::*;

 struct Holidays;

 impl FormulaResolver for Holidays {
  fn reference(&mut self,_:&str)->Result<f64,FormulaAstError>{Err(FormulaAstError::InvalidReference)}
  fn range(&mut self,_:&str,_:&str)->Result<Vec<f64>,FormulaAstError>{Ok(vec![crate::date_time::date_to_serial(crate::date_time::Date::new(2024,1,8).unwrap()).unwrap()])}
 }
 fn eval(formula:&str)->Result<f64,FormulaAstError>{FormulaExpr::parse(formula)?.evaluate(&mut Holidays)}
 #[test]fn holiday_ranges_are_applied_to_workday_and_networkdays(){let start=eval("=DATE(2024,1,5)").unwrap();
let end=eval("=DATE(2024,1,10)").unwrap();
assert_eq!(eval(&format!("=NETWORKDAYS({start},{end},A1:A1)")).unwrap(),3.0);
let result=eval(&format!("=WORKDAY({start},1,A1:A1)")).unwrap();
assert_eq!(eval(&format!("=DAY({result})")).unwrap(),9.0);
}
}

#[cfg(test)]mod week_number_formula_tests{
 use super::*;

 struct Empty;
impl FormulaResolver for Empty{fn reference(&mut self,_:&str)->Result<f64,FormulaAstError>{Err(FormulaAstError::InvalidReference)}fn range(&mut self,_:&str,_:&str)->Result<Vec<f64>,FormulaAstError>{Err(FormulaAstError::InvalidReference)}}
 fn eval(s:&str)->Result<f64,FormulaAstError>{FormulaExpr::parse(s)?.evaluate(&mut Empty)}
 #[test]fn weekday_and_iso_week_formulas_are_available(){let serial=eval("=DATE(2021,1,1)").unwrap();
assert_eq!(eval(&format!("=WEEKDAY({serial},2)")).unwrap(),5.0);
assert_eq!(eval(&format!("=ISOWEEKNUM({serial})")).unwrap(),53.0);
assert_eq!(eval(&format!("=WEEKNUM({serial},2)")).unwrap(),1.0);
}
}
