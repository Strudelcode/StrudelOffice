//! Excel-compatible date/time serial arithmetic with explicit 1900-system semantics.
use std::fmt;

pub const MAX_DATE_SERIAL:f64=2_958_465.0;

pub const MAX_WORKDAY_STEPS:u32=1_000_000;

#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub struct Date{pub year:i32,pub month:u8,pub day:u8}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Time{pub hour:u8,pub minute:u8,pub second:u8}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct DateTime{pub date:Date,pub time:Time}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum DateTimeError{InvalidDate,InvalidTime,InvalidSerial,PhantomLeapDay,InvalidArgument,Overflow}
impl fmt::Display for DateTimeError{fn fmt(&self,f:&mut fmt::Formatter<'_>)->fmt::Result{f.write_str(match self{Self::InvalidDate=>"date is invalid",Self::InvalidTime=>"time is invalid",Self::InvalidSerial=>"date serial is invalid",Self::PhantomLeapDay=>"serial 60 is the fictitious 1900-02-29",Self::InvalidArgument=>"date function argument is invalid",Self::Overflow=>"date calculation overflowed"})}}
impl std::error::Error for DateTimeError{}
impl Date{
 pub fn new(year:i32,month:u8,day:u8)->Result<Self,DateTimeError>{let d=Self{year,month,day};
if !(1..=9999).contains(&year)||!(1..=12).contains(&month)||day==0||day>days_in_month(year,month){Err(DateTimeError::InvalidDate)}else{Ok(d)}}
 pub fn weekday(self)->u8{let days=days_from_civil(self.year,self.month, self.day);
((days+4).rem_euclid(7))as u8}
 pub fn day_of_year(self)->u16{let before=(1..self.month).map(|m|days_in_month(self.year,m)as u16).sum::<u16>();
before+self.day as u16}
 pub fn add_days(self,days:i64)->Result<Self,DateTimeError>{let base=days_from_civil(self.year,self.month,self.day);
let target=base.checked_add(days).ok_or(DateTimeError::Overflow)?;
let(y,m,d)=civil_from_days(target);
Self::new(y,m,d)}
 pub fn add_months(self,months:i32)->Result<Self,DateTimeError>{let index=(self.year-1).checked_mul(12).and_then(|v|v.checked_add(self.month as i32-1)).and_then(|v|v.checked_add(months)).ok_or(DateTimeError::Overflow)?;
let year=index.div_euclid(12)+1;
let month=index.rem_euclid(12)as u8+1;
let day=self.day.min(days_in_month(year,month));
Self::new(year,month,day)}
 pub fn is_leap_year(year:i32)->bool{year%4==0&&(year%100!=0||year%400==0)}
}
impl Time{pub fn new(hour:u8,minute:u8,second:u8)->Result<Self,DateTimeError>{if hour>23||minute>59||second>59{Err(DateTimeError::InvalidTime)}else{Ok(Self{hour,minute,second})}}pub fn seconds(self)->u32{self.hour as u32*3600+self.minute as u32*60+self.second as u32}}
impl DateTime{
 pub fn serial(self)->Result<f64,DateTimeError>{let day=date_to_serial(self.date)?;
Ok(day+self.time.seconds()as f64/86400.0)}
 pub fn from_serial(serial:f64)->Result<Self,DateTimeError>{if !serial.is_finite()||serial<1.0||serial>MAX_DATE_SERIAL+0.999_999{return Err(DateTimeError::InvalidSerial);
}let whole=serial.floor()as u32;
if whole==60{return Err(DateTimeError::PhantomLeapDay);
}let fraction=serial-whole as f64;
let rounded=(fraction*86400.0).round() as u32;
let (day,seconds)=if rounded>=86400{if whole==59||whole>=MAX_DATE_SERIAL as u32{(whole,86_399)}else{(whole.checked_add(1).ok_or(DateTimeError::Overflow)?,0)}}else{(whole,rounded)};
Ok(Self{date:serial_to_date(day)?,time:Time::new((seconds/3600)as u8,((seconds%3600)/60)as u8,(seconds%60)as u8)?})}
}
pub fn date_to_serial(date:Date)->Result<f64,DateTimeError>{Date::new(date.year,date.month,date.day)?;
if date < (Date{year:1900,month:1,day:1}){return Err(DateTimeError::InvalidDate);
}let days=days_from_civil(date.year,date.month,date.day)-days_from_civil(1899,12,31);
Ok((days+if date >= (Date{year:1900,month:3,day:1}){1}else{0})as f64)}
pub fn serial_to_date(serial:u32)->Result<Date,DateTimeError>{if serial==0||serial>MAX_DATE_SERIAL as u32{return Err(DateTimeError::InvalidSerial);
}if serial==60{return Err(DateTimeError::PhantomLeapDay);
}let adjusted=if serial>60{serial as i64-1}else{serial as i64};
let epoch=days_from_civil(1899,12,31);
let(y,m,d)=civil_from_days(epoch+adjusted);
Date::new(y,m,d)}
pub fn days_in_month(year:i32,month:u8)->u8{match month{1|3|5|7|8|10|12=>31,4|6|9|11=>30,2=>if Date::is_leap_year(year){29}else{28},_=>0}}
fn days_from_civil(y:i32,m:u8,d:u8)->i64{let y=y-(m<=2)as i32;
let era=y.div_euclid(400);
let yoe=y-era*400;
let mp=m as i32+if m>2{-3}else{9};
let doy=(153*mp+2)/5+d as i32-1;
let doe=yoe*365+yoe/4-yoe/100+doy;
era as i64*146097+doe as i64-719468}
fn civil_from_days(z:i64)->(i32,u8,u8){let z=z+719468;
let era=z.div_euclid(146097);
let doe=z-era*146097;
let yoe=(doe-doe/1460+doe/36524-doe/146096)/365;
let y=yoe as i32+era as i32*400;
let doy=doe-(365*yoe+yoe/4-yoe/100);
let mp=(5*doy+2)/153;
let d=(doy-(153*mp+2)/5+1)as u8;
let m=(mp+if mp<10{3}else{-9})as u8;
 (y+(m<=2)as i32,m,d)}
pub fn parse_iso_date(value:&str)->Result<Date,DateTimeError>{let mut p=value.split('-');
let y=p.next().ok_or(DateTimeError::InvalidDate)?.parse().map_err(|_|DateTimeError::InvalidDate)?;
let m=p.next().ok_or(DateTimeError::InvalidDate)?.parse().map_err(|_|DateTimeError::InvalidDate)?;
let d=p.next().ok_or(DateTimeError::InvalidDate)?.parse().map_err(|_|DateTimeError::InvalidDate)?;
if p.next().is_some(){return Err(DateTimeError::InvalidDate);
}Date::new(y,m,d)}
pub fn date(year:i32,month:i32,day:i32)->Result<Date,DateTimeError>{if !(-100_000..=100_000).contains(&month)||!(-100_000..=100_000).contains(&day){return Err(DateTimeError::InvalidArgument);
}if !(1..=9999).contains(&year){return Err(DateTimeError::InvalidArgument);
}let base=Date::new(year,1,1)?;
let month_offset=month-1;
let normalized=base.add_months(month_offset)?;
normalized.add_days(day as i64-1)}
pub fn time(hour:i32,minute:i32,second:i32)->Result<f64,DateTimeError>{let total=hour as i64*3600+minute as i64*60+second as i64;
Ok(total.rem_euclid(86400)as f64/86400.0)}
pub fn year(serial:f64)->Result<i32,DateTimeError>{Ok(DateTime::from_serial(serial)?.date.year)}
pub fn month(serial:f64)->Result<u8,DateTimeError>{Ok(DateTime::from_serial(serial)?.date.month)}
pub fn day(serial:f64)->Result<u8,DateTimeError>{Ok(DateTime::from_serial(serial)?.date.day)}
pub fn hour(serial:f64)->Result<u8,DateTimeError>{Ok(DateTime::from_serial(serial)?.time.hour)}
pub fn minute(serial:f64)->Result<u8,DateTimeError>{Ok(DateTime::from_serial(serial)?.time.minute)}
pub fn second(serial:f64)->Result<u8,DateTimeError>{Ok(DateTime::from_serial(serial)?.time.second)}
pub fn edate(serial:f64,months:i32)->Result<f64,DateTimeError>{date_to_serial(DateTime::from_serial(serial)?.date.add_months(months)?)}
pub fn eomonth(serial:f64,months:i32)->Result<f64,DateTimeError>{let d=DateTime::from_serial(serial)?.date.add_months(months)?;
date_to_serial(Date::new(d.year,d.month,days_in_month(d.year,d.month))?)}
pub fn networkdays(start:Date,end:Date,holidays:&[Date])->i64{let direction=if end>=start{1i64}else{-1i64};
let(first,last)=if direction>0{(start,end)}else{(end,start)};
let span=days_from_civil(last.year,last.month,last.day)-days_from_civil(first.year,first.month,first.day)+1;
let full_weeks=span/7;
let mut count=full_weeks*5;
let remainder=span%7;
for offset in 0..remainder{let weekday=(first.weekday()as i64+offset)%7;
if weekday!=0&&weekday!=6{count+=1;
}}let unique=holidays.iter().copied().collect::<std::collections::BTreeSet<_>>();
for holiday in unique{if holiday>=first&&holiday<=last{let weekday=holiday.weekday();
if weekday!=0&&weekday!=6{count-=1;
}}}count*direction}
pub fn workday(start:Date,days:i32,holidays:&[Date])->Result<Date,DateTimeError>{if days==0{return Ok(start);
}if days.unsigned_abs()>MAX_WORKDAY_STEPS{return Err(DateTimeError::InvalidArgument);
}let direction=if days>0{1}else{-1};
let mut remaining=days.unsigned_abs();
let mut cursor=start;
let holiday_set=holidays.iter().copied().collect::<std::collections::BTreeSet<_>>();
while remaining>0{cursor=cursor.add_days(direction)?;
let wd=cursor.weekday();
if wd!=0&&wd!=6&&!holiday_set.contains(&cursor){remaining-=1;
}}Ok(cursor)}
pub fn weekday(serial:f64,return_type:u8)->Result<u8,DateTimeError>{let date=DateTime::from_serial(serial)?.date;
let sunday_zero=date.weekday();
match return_type{1=>Ok(sunday_zero+1),2=>Ok(((sunday_zero+6)%7)+1),3=>Ok((sunday_zero+6)%7),_=>Err(DateTimeError::InvalidArgument)}}
pub fn weeknum(serial:f64,return_type:u8)->Result<u8,DateTimeError>{let date=DateTime::from_serial(serial)?.date;
let first=Date::new(date.year,1,1)?;
let offset=match return_type{1=>first.weekday(),2=>(first.weekday()+6)%7,_=>return Err(DateTimeError::InvalidArgument)};
Ok(((date.day_of_year()-1+offset as u16)/7+1)as u8)}
pub fn isoweeknum(serial:f64)->Result<u8,DateTimeError>{let date=DateTime::from_serial(serial)?.date;
let monday_one=((date.weekday()+6)%7+1)as i32;
let mut week=(date.day_of_year()as i32-monday_one+10)/7;
if week<1{week=weeks_in_iso_year(date.year-1)as i32;
}else if week>weeks_in_iso_year(date.year)as i32{week=1;
}Ok(week as u8)}
fn weeks_in_iso_year(year:i32)->u8{let jan1=Date::new(year,1,1).map(|d|d.weekday()).unwrap_or(0);
if jan1==4||(jan1==3&&Date::is_leap_year(year)){53}else{52}}
pub fn days360(start:Date,end:Date,european:bool)->i32{let d1=if european{start.day.min(30)}else{if start.day==31{30}else{start.day}};
let d2=if european{end.day.min(30)}else{if end.day==31&&d1==30{30}else{end.day}};
(end.year-start.year)*360+(end.month as i32-start.month as i32)*30+d2 as i32-d1 as i32}
#[cfg(test)]mod tests{
 use super::*;

 #[test]fn validates_gregorian_dates_and_leap_days(){assert!(Date::new(2024,2,29).is_ok());
assert!(Date::new(2023,2,29).is_err());
assert!(Date::new(1900,2,29).is_err());
}
 #[test]fn roundtrips_dates_around_excel_leap_bug(){for d in [Date::new(1900,1,1).unwrap(),Date::new(1900,2,28).unwrap(),Date::new(1900,3,1).unwrap(),Date::new(2026,12,17).unwrap()]{assert_eq!(serial_to_date(date_to_serial(d).unwrap()as u32).unwrap(),d);
}assert_eq!(serial_to_date(60),Err(DateTimeError::PhantomLeapDay));
}
 #[test]fn weekday_and_day_of_year_are_correct(){let d=Date::new(2024,1,1).unwrap();
assert_eq!(d.weekday(),1);
assert_eq!(d.day_of_year(),1);
assert_eq!(Date::new(2024,12,31).unwrap().day_of_year(),366);
}
 #[test]fn month_arithmetic_clamps_to_month_end(){assert_eq!(Date::new(2024,1,31).unwrap().add_months(1).unwrap(),Date::new(2024,2,29).unwrap());
}
 #[test]fn datetime_preserves_fractional_day(){let dt=DateTime{date:Date::new(2026,12,17).unwrap(),time:Time::new(13,14,15).unwrap()};
let restored=DateTime::from_serial(dt.serial().unwrap()).unwrap();
assert_eq!(restored,dt);
}
 #[test]fn iso_parser_is_strict(){assert_eq!(parse_iso_date("2026-12-17").unwrap(),Date::new(2026,12,17).unwrap());
assert!(parse_iso_date("2026-13-01").is_err());
assert!(parse_iso_date("2026-01-01-extra").is_err());
}
 #[test]fn date_and_time_functions_normalize_components(){assert_eq!(date(2024,13,1).unwrap(),Date::new(2025,1,1).unwrap());
assert_eq!(time(25,0,0).unwrap(),1.0/24.0);
}
 #[test]fn month_end_and_edate_follow_excel_rules(){let serial=date_to_serial(Date::new(2024,1,31).unwrap()).unwrap();
assert_eq!(serial_to_date(edate(serial,1).unwrap()as u32).unwrap(),Date::new(2024,2,29).unwrap());
assert_eq!(serial_to_date(eomonth(serial,1).unwrap()as u32).unwrap(),Date::new(2024,2,29).unwrap());
}
 #[test]fn workday_and_networkdays_skip_weekends_and_holidays(){let start=Date::new(2024,1,5).unwrap();
let holiday=Date::new(2024,1,8).unwrap();
assert_eq!(workday(start,1,&[holiday]).unwrap(),Date::new(2024,1,9).unwrap());
assert_eq!(networkdays(start,Date::new(2024,1,10).unwrap(),&[holiday]),3);
}
 #[test]fn thirty_360_supports_european_and_us_conventions(){assert_eq!(days360(Date::new(2024,1,31).unwrap(),Date::new(2024,2,29).unwrap(),true),29);
}
}

#[cfg(test)]mod week_number_tests{
 use super::*;

 #[test]fn weekday_supports_excel_return_conventions(){let serial=date_to_serial(Date::new(2024,1,1).unwrap()).unwrap();
assert_eq!(weekday(serial,1).unwrap(),2);
assert_eq!(weekday(serial,2).unwrap(),1);
assert_eq!(weekday(serial,3).unwrap(),0);
}
 #[test]fn iso_week_numbers_cross_year_boundaries(){let dec=date_to_serial(Date::new(2021,1,1).unwrap()).unwrap();
let jan=date_to_serial(Date::new(2021,1,4).unwrap()).unwrap();
assert_eq!(isoweeknum(dec).unwrap(),53);
assert_eq!(isoweeknum(jan).unwrap(),1);
}
 #[test]fn weeknum_supports_sunday_and_monday_starts(){let jan1=date_to_serial(Date::new(2024,1,1).unwrap()).unwrap();
assert_eq!(weeknum(jan1,1).unwrap(),1);
assert_eq!(weeknum(jan1,2).unwrap(),1);
}
}

#[cfg(test)]mod serial_bounds_tests{
 use super::*;

 #[test]fn rejects_dates_outside_excel_serial_epoch(){assert_eq!(date_to_serial(Date::new(1899,12,31).unwrap()),Err(DateTimeError::InvalidDate));
assert_eq!(date(10_000,1,1),Err(DateTimeError::InvalidArgument));
}
}

#[cfg(test)]mod serial_rounding_tests{
 use super::*;

 #[test]fn fractional_serials_do_not_round_into_the_phantom_leap_day(){assert_eq!(DateTime::from_serial(60.999999),Err(DateTimeError::PhantomLeapDay));
let end=DateTime::from_serial(59.999999).unwrap();
assert_eq!(end.date,Date::new(1900,2,28).unwrap());
assert_eq!(end.time,Time::new(23,59,59).unwrap());
}
 #[test]fn maximum_excel_date_clamps_fractional_rounding_safely(){let value=DateTime::from_serial(MAX_DATE_SERIAL+0.999999).unwrap();
assert_eq!(value.date,Date::new(9999,12,31).unwrap());
assert_eq!(value.time,Time::new(23,59,59).unwrap());
}
}
