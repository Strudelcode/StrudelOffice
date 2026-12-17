//! Semantic section boundaries and page-level header/footer fields.
//! This model is renderer-independent and keeps section settings bounded and serializable.
use std::ops::Range;


pub const MAX_SECTIONS: usize = 10_000;

pub const MAX_HEADER_FOOTER_BYTES: usize = 64 * 1024;

pub const MAX_SECTION_GAP: usize = 1_000_000;


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionStart { Continuous, NextPage, OddPage, EvenPage }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageNumberFormat { Decimal, DecimalLeadingZero, LowerRoman, UpperRoman, LowerAlpha, UpperAlpha }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageOrientation { Portrait, Landscape }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageMargins { pub top:f32, pub right:f32, pub bottom:f32, pub left:f32, pub header:f32, pub footer:f32 }
impl Default for PageMargins { fn default()->Self { Self{top:72.0,right:72.0,bottom:72.0,left:72.0,header:36.0,footer:36.0} } }
impl PageMargins {
    pub fn validate(self, width:f32, height:f32)->Result<Self,SectionError>{
        let values=[self.top,self.right,self.bottom,self.left,self.header,self.footer,width,height];

        if values.iter().any(|v|!v.is_finite()||*v<0.0)||width<=0.0||height<=0.0
            ||self.left+self.right>=width||self.top+self.bottom>=height
            ||self.header>self.top||self.footer>self.bottom { return Err(SectionError::InvalidMargins);
 }
        Ok(self)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeaderFooter { pub text:String, pub different_first_page:bool, pub different_odd_even:bool }
impl Default for HeaderFooter { fn default()->Self { Self{text:String::new(),different_first_page:false,different_odd_even:false} } }
impl HeaderFooter {
    pub fn validate(&self)->Result<(),SectionError>{ if self.text.len()>MAX_HEADER_FOOTER_BYTES {Err(SectionError::ResourceLimit)} else {Ok(())} }
}
#[derive(Debug, Clone, PartialEq)]
pub struct SectionSettings {
    pub start:SectionStart, pub orientation:PageOrientation, pub page_width:f32, pub page_height:f32,
    pub margins:PageMargins, pub columns:u8, pub column_gap:f32, pub page_number_start:u32,
    pub page_number_format:PageNumberFormat, pub restart_page_numbers:bool,
    pub header:HeaderFooter, pub footer:HeaderFooter,
}
impl Default for SectionSettings {
    fn default()->Self { Self{start:SectionStart::NextPage,orientation:PageOrientation::Portrait,page_width:612.0,page_height:792.0,
        margins:PageMargins::default(),columns:1,column_gap:18.0,page_number_start:1,page_number_format:PageNumberFormat::Decimal,
        restart_page_numbers:false,header:HeaderFooter::default(),footer:HeaderFooter::default()} }
}
impl SectionSettings {
    pub fn validate(&self)->Result<(),SectionError>{
        if self.columns==0||self.columns>12||!self.column_gap.is_finite()||self.column_gap<0.0||self.column_gap>500.0
            ||self.page_number_start==0||self.page_number_start>1_000_000 { return Err(SectionError::InvalidSettings);
 }
        self.margins.validate(self.page_width,self.page_height)?;
self.header.validate()?;
self.footer.validate()?;
Ok(())
    }
    pub fn effective_size(&self)->(f32,f32){match self.orientation{PageOrientation::Portrait=>(self.page_width.min(self.page_height),self.page_width.max(self.page_height)),PageOrientation::Landscape=>(self.page_width.max(self.page_height),self.page_width.min(self.page_height))}}
    pub fn column_width(&self)->Result<f32,SectionError>{self.validate()?;
let(w,_)=self.effective_size();
let available=w-self.margins.left-self.margins.right-self.column_gap*(self.columns as f32-1.0);
if available<=0.0{Err(SectionError::InvalidSettings)}else{Ok(available/self.columns as f32)}}
}
#[derive(Debug, Clone, PartialEq)]
pub struct DocumentSection { pub id:u64, pub range:Range<usize>, pub settings:SectionSettings }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SectionError { InvalidRange, Overlap, TooManySections, InvalidSettings, InvalidMargins, ResourceLimit, MissingSection }
impl std::fmt::Display for SectionError { fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidRange=>"section range is invalid",Self::Overlap=>"section ranges overlap",Self::TooManySections=>"section count limit exceeded",Self::InvalidSettings=>"section settings are invalid",Self::InvalidMargins=>"page margins are invalid",Self::ResourceLimit=>"section resource limit exceeded",Self::MissingSection=>"section does not exist"})} }
impl std::error::Error for SectionError {}

#[derive(Debug,Clone,PartialEq,Default)]
pub struct SectionMap { sections:Vec<DocumentSection>, next_id:u64 }
impl SectionMap {
    pub fn new(document_len:usize,settings:SectionSettings)->Result<Self,SectionError>{
        settings.validate()?;
Ok(Self{sections:vec![DocumentSection{id:1,range:0..document_len,settings}],next_id:2})
    }
    pub fn sections(&self)->&[DocumentSection]{&self.sections}
    pub fn section_at(&self,offset:usize)->Option<&DocumentSection>{
        self.sections.iter().find(|s|offset>=s.range.start&&(offset<s.range.end||(s.range.is_empty()&&offset==s.range.start)))
    }
    pub fn section_mut(&mut self,id:u64)->Option<&mut DocumentSection>{self.sections.iter_mut().find(|s|s.id==id)}
    pub fn split(&mut self,offset:usize,settings:SectionSettings)->Result<u64,SectionError>{
        settings.validate()?;
if self.sections.len()>=MAX_SECTIONS{return Err(SectionError::TooManySections);
}
        let index=self.sections.iter().position(|s|offset>s.range.start&&offset<s.range.end).ok_or(SectionError::InvalidRange)?;

        let old_end=self.sections[index].range.end;
self.sections[index].range.end=offset;

        let id=self.next_id;
self.next_id=self.next_id.checked_add(1).ok_or(SectionError::ResourceLimit)?;

        self.sections.insert(index+1,DocumentSection{id,range:offset..old_end,settings});
Ok(id)
    }
    pub fn remove(&mut self,id:u64)->Result<(),SectionError>{
        if self.sections.len()<=1{return Err(SectionError::MissingSection);
}
        let index=self.sections.iter().position(|s|s.id==id).ok_or(SectionError::MissingSection)?;

        if index+1<self.sections.len(){let end=self.sections[index+1].range.end;
self.sections[index+1].range.start=self.sections[index].range.start;
self.sections[index+1].range.end=end;
}
        else{let previous=index-1;
self.sections[previous].range.end=self.sections[index].range.end;
}
        self.sections.remove(index);
Ok(())
    }
    /// Rebase all boundaries after a byte-range edit. Edits must be UTF-8 boundary-aligned.
    pub fn apply_edit(&mut self,edited:Range<usize>,inserted_bytes:usize)->Result<(),SectionError>{
        if edited.start>edited.end||edited.end-edited.start>MAX_SECTION_GAP{return Err(SectionError::InvalidRange);
}
        let removed=edited.end-edited.start;
let delta=inserted_bytes as i128-removed as i128;

        let mut staged=self.sections.clone();

        for section in &mut staged{
            if section.range.start>=edited.end{section.range.start=shift(section.range.start,delta)?;
}
            else if section.range.start>edited.start{return Err(SectionError::Overlap);
}
            if section.range.end>=edited.end{section.range.end=shift(section.range.end,delta)?;
}
            else if section.range.end>edited.start{return Err(SectionError::Overlap);
}
            if section.range.start>section.range.end{return Err(SectionError::InvalidRange);
}
        }
        self.sections=staged;

        Ok(())
    }
    pub fn validate(&self,document_len:usize)->Result<(),SectionError>{
        if self.sections.is_empty()||self.sections.len()>MAX_SECTIONS{return Err(SectionError::TooManySections);
}
        let mut cursor=0;

        for s in &self.sections{s.settings.validate()?;
if s.range.start!=cursor||s.range.start>s.range.end||s.range.end>document_len{return Err(SectionError::Overlap);
}cursor=s.range.end;
}
        if cursor!=document_len{return Err(SectionError::InvalidRange);
}Ok(())
    }
}
fn shift(value:usize,delta:i128)->Result<usize,SectionError>{let shifted=value as i128+delta;
if shifted<0||shifted>usize::MAX as i128{Err(SectionError::ResourceLimit)}else{Ok(shifted as usize)}}

pub fn format_page_number(value:u32,format:PageNumberFormat)->String{
    match format{PageNumberFormat::Decimal=>value.to_string(),PageNumberFormat::DecimalLeadingZero=>format!("{value:02}"),
        PageNumberFormat::LowerRoman=>roman(value).to_lowercase(),PageNumberFormat::UpperRoman=>roman(value),
        PageNumberFormat::LowerAlpha=>alpha(value).to_lowercase(),PageNumberFormat::UpperAlpha=>alpha(value)}
}
fn roman(mut n:u32)->String{if n==0||n>3999{return n.to_string();
}let pairs=[(1000,"M"),(900,"CM"),(500,"D"),(400,"CD"),(100,"C"),(90,"XC"),(50,"L"),(40,"XL"),(10,"X"),(9,"IX"),(5,"V"),(4,"IV"),(1,"I")];
let mut out=String::new();
for(v,s)in pairs{while n>=v{out.push_str(s);
n-=v;
}}out}
fn alpha(mut n:u32)->String{if n==0{return "0".into();
}let mut out=Vec::new();
while n>0{n-=1;
out.push((b'A'+(n%26)as u8)as char);
n/=26;
}out.iter().rev().collect()}

#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct PageFieldContext{pub physical_page:u32,pub section_page:u32,pub total_pages:u32,pub section_total_pages:u32}
pub fn render_page_field(token:&str,ctx:PageFieldContext,format:PageNumberFormat)->Option<String>{
    let value=match token{"PAGE"=>ctx.section_page,"NUMPAGES"=>ctx.total_pages,"SECTIONPAGES"=>ctx.section_total_pages,"PHYSICALPAGE"=>ctx.physical_page,_=>return None};

    Some(format_page_number(value,format))
}

#[cfg(test)]mod tests{
 use super::*;

 #[test]fn sections_cover_document_and_split_without_gaps(){let mut m=SectionMap::new(100,SectionSettings::default()).unwrap();
let id=m.split(40,SectionSettings{orientation:PageOrientation::Landscape,..SectionSettings::default()}).unwrap();
assert_eq!(m.sections()[0].range,0..40);
assert_eq!(m.sections()[1].range,40..100);
assert_eq!(m.section_at(50).unwrap().id,id);
m.validate(100).unwrap();
}
 #[test]fn edit_rebases_following_boundaries(){let mut m=SectionMap::new(100,SectionSettings::default()).unwrap();
m.split(40,SectionSettings::default()).unwrap();
m.apply_edit(10..20,5).unwrap();
assert_eq!(m.sections()[0].range,0..35);
assert_eq!(m.sections()[1].range,35..95);
m.validate(95).unwrap();
}
 #[test]fn rejects_overlapping_and_out_of_bounds_ranges(){let mut m=SectionMap::new(10,SectionSettings::default()).unwrap();
m.sections[0].range=2..10;
assert_eq!(m.validate(10),Err(SectionError::Overlap));
}
 #[test]fn removing_section_merges_its_range(){let mut m=SectionMap::new(30,SectionSettings::default()).unwrap();
let id=m.split(10,SectionSettings::default()).unwrap();
m.remove(id).unwrap();
assert_eq!(m.sections().len(),1);
assert_eq!(m.sections()[0].range,0..30);
}
 #[test]fn columns_respect_gaps_and_margins(){let s=SectionSettings{columns:2,column_gap:20.0,..SectionSettings::default()};
assert_eq!(s.column_width().unwrap(),224.0);
}
 #[test]fn orientation_swaps_effective_dimensions(){let s=SectionSettings{orientation:PageOrientation::Landscape,..SectionSettings::default()};
assert_eq!(s.effective_size(),(792.0,612.0));
}
 #[test]fn page_fields_render_numbering_formats(){assert_eq!(format_page_number(14,PageNumberFormat::UpperRoman),"XIV");
assert_eq!(format_page_number(27,PageNumberFormat::UpperAlpha),"AA");
let c=PageFieldContext{physical_page:5,section_page:2,total_pages:10,section_total_pages:4};
assert_eq!(render_page_field("NUMPAGES",c,PageNumberFormat::Decimal).as_deref(),Some("10"));
}
 #[test]fn invalid_margins_are_rejected(){let s=SectionSettings{margins:PageMargins{left:400.0,..PageMargins::default()},..SectionSettings::default()};
assert_eq!(s.column_width(),Err(SectionError::InvalidMargins));
}
}
