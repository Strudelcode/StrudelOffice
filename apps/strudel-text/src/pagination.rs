//! Multi-section page pagination with columns, widow/orphan and keep rules.
pub const MAX_DOCUMENT_PARAGRAPHS:usize=100_000;
pub const MAX_PAGE_COUNT:usize=100_000;
pub const MAX_LINES_PER_PARAGRAPH:usize=100_000;
pub const MAX_COLUMNS:u8=8;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum PageNumberStyle{Arabic,LowerRoman,UpperRoman,LowerLetter,UpperLetter}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum SectionStart{Continuous,NextPage,OddPage,EvenPage}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct PageGeometry{
    pub width:f32,
    pub height:f32,
    pub margin_top:f32,
    pub margin_right:f32,
    pub margin_bottom:f32,
    pub margin_left:f32,
    pub header_distance:f32,
    pub footer_distance:f32,
    pub columns:u8,
    pub column_gap:f32,
}
impl Default for PageGeometry{
    fn default()->Self{
        Self{
            width:595.28,
            height:841.89,
            margin_top:72.0,
            margin_right:56.0,
            margin_bottom:72.0,
            margin_left:56.0,
            header_distance:28.0,
            footer_distance:28.0,
            columns:1,
            column_gap:24.0,
        }
    }
}
impl PageGeometry{
    pub fn content_width(self)->f32{
        self.width-self.margin_left-self.margin_right
    }
    pub fn content_height(self)->f32{
        self.height-self.margin_top-self.margin_bottom
    }
    pub fn column_width(self)->f32{
        (self.content_width()-self.column_gap*(self.columns.saturating_sub(1) as f32))/self.columns as f32
    }
    pub fn validate(self)->Result<Self,PaginationError>{
        if [self.width,self.height,self.margin_top,self.margin_right,self.margin_bottom,self.margin_left,
            self.header_distance,self.footer_distance,self.column_gap].iter().any(|value|!value.is_finite())
            ||self.width<=0.0||self.height<=0.0
            ||self.margin_top<0.0||self.margin_right<0.0||self.margin_bottom<0.0||self.margin_left<0.0
            ||self.header_distance<0.0||self.footer_distance<0.0
            ||self.columns==0||self.columns>MAX_COLUMNS||self.column_gap<0.0
            ||self.content_width()<=0.0||self.content_height()<=0.0||self.column_width()<=0.0{
            return Err(PaginationError::InvalidGeometry);
        }
        Ok(self)
    }
}
#[derive(Debug,Clone,PartialEq)]
pub struct SectionSettings{
    pub id:u64,
    pub start_paragraph:usize,
    pub start:SectionStart,
    pub geometry:PageGeometry,
    pub page_number_start:u32,
    pub page_number_style:PageNumberStyle,
    pub different_first_page:bool,
    pub mirror_margins:bool,
}
#[derive(Debug,Clone,PartialEq)]
pub struct ParagraphBlock{
    pub id:u64,
    pub section_id:u64,
    pub line_heights:Vec<f32>,
    pub space_before:f32,
    pub space_after:f32,
    pub keep_with_next:bool,
    pub keep_together:bool,
    pub page_break_before:bool,
    pub page_break_after:bool,
    pub widow_lines:u8,
    pub orphan_lines:u8,
}
impl ParagraphBlock{
    pub fn validate(&self)->Result<(),PaginationError>{
        if self.id==0||self.section_id==0||self.line_heights.is_empty()||self.line_heights.len()>MAX_LINES_PER_PARAGRAPH
            ||self.space_before<0.0||self.space_after<0.0
            ||!self.space_before.is_finite()||!self.space_after.is_finite()
            ||self.line_heights.iter().any(|height|!height.is_finite()||*height<=0.0){
            return Err(PaginationError::InvalidParagraph);
        }
        if self.widow_lines>8||self.orphan_lines>8||!self.total_height().is_finite(){return Err(PaginationError::InvalidParagraph);}
        Ok(())
    }
    pub fn total_height(&self)->f32{self.line_heights.iter().sum::<f32>()+self.space_before+self.space_after}
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct ColumnGeometry{pub x:f32,pub y:f32,pub width:f32,pub height:f32}
#[derive(Debug,Clone,PartialEq)]
pub struct ParagraphFragment{
    pub paragraph_id:u64,
    pub paragraph_index:usize,
    pub first_line:usize,
    pub line_count:usize,
    pub page_index:usize,
    pub column_index:u8,
    pub bounds:ColumnGeometry,
    pub continued_from_previous:bool,
    pub continues_on_next:bool,
}
#[derive(Debug,Clone,PartialEq)]
pub struct PageLayout{
    pub index:usize,
    pub section_id:u64,
    pub section_page_number:u32,
    pub display_number:String,
    pub geometry:PageGeometry,
    pub fragments:Vec<ParagraphFragment>,
    pub first_page_of_section:bool,
}
#[derive(Debug,Clone,PartialEq)]
pub struct PaginationResult{
    pub pages:Vec<PageLayout>,
    pub paragraph_to_pages:Vec<Vec<usize>>,
    pub total_lines:usize,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum PaginationError{
    InvalidGeometry,
    InvalidParagraph,
    InvalidSection,
    TooManyParagraphs,
    TooManyPages,
    MissingSection,
    InvalidSectionOrder,
}
impl std::fmt::Display for PaginationError{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.write_str(match self{
            Self::InvalidGeometry=>"page geometry is invalid",
            Self::InvalidParagraph=>"paragraph layout data is invalid",
            Self::InvalidSection=>"section settings are invalid",
            Self::TooManyParagraphs=>"document exceeds paragraph limit",
            Self::TooManyPages=>"document exceeds page limit",
            Self::MissingSection=>"paragraph references a missing section",
            Self::InvalidSectionOrder=>"section start positions are not ordered",
        })
    }
}
impl std::error::Error for PaginationError{}
fn roman(mut value:u32)->String{
    let pairs=[(1000,"M"),(900,"CM"),(500,"D"),(400,"CD"),(100,"C"),(90,"XC"),(50,"L"),(40,"XL"),(10,"X"),(9,"IX"),(5,"V"),(4,"IV"),(1,"I")];
    let mut output=String::new();
    for(number,symbol)in pairs{while value>=number{output.push_str(symbol);value-=number;}}
    output
}
fn number_label(value:u32,style:PageNumberStyle)->String{
    match style{
        PageNumberStyle::Arabic=>value.to_string(),
        PageNumberStyle::LowerRoman=>roman(value).to_lowercase(),
        PageNumberStyle::UpperRoman=>roman(value),
        PageNumberStyle::LowerLetter=>letter(value).to_lowercase(),
        PageNumberStyle::UpperLetter=>letter(value),
    }
}
fn letter(mut value:u32)->String{
    let mut output=String::new();
    while value>0{let remainder=((value-1)%26) as u8;output.insert(0,char::from(b'A'+remainder));value=(value-1)/26;}
    output
}
#[derive(Debug,Clone)]
struct Cursor{page:usize,column:u8,y:f32,section_page:u32}
pub fn paginate(
    paragraphs:&[ParagraphBlock],
    sections:&[SectionSettings],
)->Result<PaginationResult,PaginationError>{
    if paragraphs.len()>MAX_DOCUMENT_PARAGRAPHS{return Err(PaginationError::TooManyParagraphs);}
    if sections.is_empty(){return Err(PaginationError::InvalidSection);}
    let mut previous_start=None;
    let mut section_map=std::collections::BTreeMap::new();
    for section in sections{
        section.geometry.validate()?;
        if section.id==0||section.page_number_start==0||section.start_paragraph>paragraphs.len(){return Err(PaginationError::InvalidSection);}
        if previous_start.is_some_and(|start|start>=section.start_paragraph){return Err(PaginationError::InvalidSectionOrder);}
        previous_start=Some(section.start_paragraph);
        if section_map.insert(section.id,section).is_some(){return Err(PaginationError::InvalidSection);}
    }
    for paragraph in paragraphs{
        paragraph.validate()?;
        if !section_map.contains_key(&paragraph.section_id){return Err(PaginationError::MissingSection);}
    }
    let mut result=PaginationResult{pages:Vec::new(),paragraph_to_pages:vec![Vec::new();paragraphs.len()],total_lines:0};
    let mut active_section:Option<u64>=None;
    let mut cursor:Option<Cursor>=None;
    for(index,paragraph)in paragraphs.iter().enumerate(){
        let section=section_map.get(&paragraph.section_id).copied().ok_or(PaginationError::MissingSection)?;
        let new_section=active_section!=Some(section.id);
        if new_section{
            if let Some(previous)=cursor.as_ref(){
                match section.start{
                    SectionStart::Continuous=>{},
                    SectionStart::NextPage=>new_page(&mut result,section,previous.page+1)?,
                    SectionStart::OddPage=>{
                        let next=previous.page+1;
                        let target=if next%2==0{next}else{next+1};
                        new_page(&mut result,section,target)?;
                    },
                    SectionStart::EvenPage=>{
                        let next=previous.page+1;
                        let target=if next%2==1{next}else{next+1};
                        new_page(&mut result,section,target)?;
                    },
                }
            }
            active_section=Some(section.id);
            if cursor.is_none(){new_page(&mut result,section,0)?;}
            else if section.start==SectionStart::Continuous{
                let page_index=cursor.as_ref().unwrap().page;
                let page=result.pages.get_mut(page_index).ok_or(PaginationError::InvalidSection)?;
                page.section_id=section.id;
                page.geometry=section.geometry;
                page.section_page_number=section.page_number_start;
                page.display_number=number_label(section.page_number_start,section.page_number_style);
                page.first_page_of_section=true;
            }
            cursor=Some(cursor_for_last_page(&result,section)?);
        }
        let geometry=section.geometry;
        let mut current=cursor.take().ok_or(PaginationError::InvalidSection)?;
        if paragraph.page_break_before&&current.y>geometry.margin_top{
            new_page(&mut result,section,current.page+1)?;
            current=cursor_for_last_page(&result,section)?;
        }
        let remaining_lines=paragraph.line_heights.len();
        let full_height=paragraph.total_height();
        let available=geometry.height-geometry.margin_bottom-current.y;
        let keep_together=paragraph.keep_together||paragraph.keep_with_next;
        if keep_together&&full_height>available&&current.y>geometry.margin_top{
            advance_column_or_page(&mut result,section,&mut current)?;
        }
        current.y+=paragraph.space_before;
        let mut first_line=0usize;
        while first_line<remaining_lines{
            let available_height=(geometry.height-geometry.margin_bottom-current.y).max(0.0);
            let mut line_count=0usize;
            let mut used=0.0f32;
            while first_line+line_count<remaining_lines{
                let height=paragraph.line_heights[first_line+line_count];
                if used+height>available_height&&line_count>0{break;}
                if height>available_height&&line_count==0&&current.y>geometry.margin_top{break;}
                if height>available_height&&line_count==0{line_count=1;used=height;break;}
                used+=height;line_count+=1;
            }
            if line_count==0{
                advance_column_or_page(&mut result,section,&mut current)?;
                continue;
            }
            let remaining=remaining_lines-first_line-line_count;
            if first_line==0&&remaining>0&&line_count<paragraph.orphan_lines.max(1) as usize&&current.y>geometry.margin_top{
                advance_column_or_page(&mut result,section,&mut current)?;
                continue;
            }
            if remaining>0&&remaining<paragraph.widow_lines.max(1) as usize&&line_count>paragraph.orphan_lines.max(1) as usize{
                let move_count=paragraph.widow_lines.max(1) as usize-remaining;
                if line_count>move_count+paragraph.orphan_lines.max(1) as usize{
                    line_count-=move_count;
                    used=paragraph.line_heights[first_line..first_line+line_count].iter().sum();
                }
            }
            let column_x=geometry.margin_left+current.column as f32*(geometry.column_width()+geometry.column_gap);
            let fragment=ParagraphFragment{
                paragraph_id:paragraph.id,paragraph_index:index,first_line,line_count,
                page_index:current.page,column_index:current.column,
                bounds:ColumnGeometry{x:column_x,y:current.y,width:geometry.column_width(),height:used},
                continued_from_previous:first_line>0,
                continues_on_next:first_line+line_count<remaining_lines,
            };
            let page=result.pages.get_mut(current.page).ok_or(PaginationError::InvalidSection)?;
            page.fragments.push(fragment);
            if !result.paragraph_to_pages[index].contains(&current.page){result.paragraph_to_pages[index].push(current.page);}
            result.total_lines+=line_count;
            current.y+=used;
            first_line+=line_count;
            if first_line<remaining_lines{advance_column_or_page(&mut result,section,&mut current)?;}
        }
        current.y+=paragraph.space_after;
        if paragraph.page_break_after{new_page(&mut result,section,current.page+1)?;current=cursor_for_last_page(&result,section)?;}
        cursor=Some(current);
    }
    Ok(result)
}
fn new_page(result:&mut PaginationResult,section:&SectionSettings,index:usize)->Result<(),PaginationError>{
    if result.pages.len()>=MAX_PAGE_COUNT{return Err(PaginationError::TooManyPages);}
    while result.pages.len()<=index{
        if result.pages.len()>=MAX_PAGE_COUNT{return Err(PaginationError::TooManyPages);}
        let page_index=result.pages.len();
        let section_pages=result.pages.iter().filter(|page|page.section_id==section.id).count() as u32;
        let page_number=section.page_number_start+section_pages;
        result.pages.push(PageLayout{
            index:page_index,section_id:section.id,section_page_number:page_number,
            display_number:number_label(page_number,section.page_number_style),
            geometry:section.geometry,fragments:Vec::new(),
            first_page_of_section:page_index==index,
        });
    }
    Ok(())
}
fn cursor_for_last_page(result:&PaginationResult,section:&SectionSettings)->Result<Cursor,PaginationError>{
    let page=result.pages.last().ok_or(PaginationError::InvalidSection)?;
    Ok(Cursor{page:page.index,column:0,y:section.geometry.margin_top})
}
fn advance_column_or_page(result:&mut PaginationResult,section:&SectionSettings,cursor:&mut Cursor)->Result<(),PaginationError>{
    if cursor.column+1<section.geometry.columns{
        cursor.column+=1;cursor.y=section.geometry.margin_top;
    }else{
        let next=cursor.page+1;new_page(result,section,next)?;
        *cursor=cursor_for_last_page(result,section)?;
    }
    Ok(())
}
impl PaginationResult{
    pub fn page_count(&self)->usize{self.pages.len()}
    pub fn fragments_for_paragraph(&self,id:u64)->impl Iterator<Item=&ParagraphFragment>{
        self.pages.iter().flat_map(|page|page.fragments.iter()).filter(move|fragment|fragment.paragraph_id==id)
    }
    pub fn page_for_paragraph(&self,index:usize)->Option<usize>{self.paragraph_to_pages.get(index)?.first().copied()}
    pub fn total_fragments(&self)->usize{self.pages.iter().map(|page|page.fragments.len()).sum()}
}
#[cfg(test)]
mod tests{
    use super::*;
    fn section(columns:u8)->SectionSettings{
        SectionSettings{id:1,start_paragraph:0,start:SectionStart::NextPage,geometry:PageGeometry{width:300.0,height:220.0,margin_top:20.0,margin_right:20.0,margin_bottom:20.0,margin_left:20.0,header_distance:8.0,footer_distance:8.0,columns,column_gap:12.0},page_number_start:1,page_number_style:PageNumberStyle::Arabic,different_first_page:false,mirror_margins:false}
    }
    fn paragraph(id:u64,lines:usize,height:f32)->ParagraphBlock{
        ParagraphBlock{id,section_id:1,line_heights:vec![height;lines],space_before:0.0,space_after:0.0,keep_with_next:false,keep_together:false,page_break_before:false,page_break_after:false,widow_lines:2,orphan_lines:2}
    }
    #[test]fn validates_page_geometry_and_column_count(){
        assert!(section(2).geometry.validate().is_ok());
        assert_eq!(section(0).geometry.validate(),Err(PaginationError::InvalidGeometry));
    }
    #[test]fn paginates_short_paragraphs_on_one_page(){
        let result=paginate(&[paragraph(1,3,12.0),paragraph(2,2,12.0)],&[section(1)]).unwrap();
        assert_eq!(result.page_count(),1);assert_eq!(result.total_lines,5);
    }
    #[test]fn moves_paragraphs_to_new_pages_when_they_do_not_fit(){
        let result=paginate(&[paragraph(1,20,12.0),paragraph(2,20,12.0)],&[section(1)]).unwrap();
        assert!(result.page_count()>1);
    }
    #[test]fn splits_long_paragraphs_across_pages(){
        let result=paginate(&[paragraph(1,40,12.0)],&[section(1)]).unwrap();
        assert!(result.fragments_for_paragraph(1).count()>1);
        assert!(result.pages.iter().flat_map(|page|&page.fragments).any(|fragment|fragment.continues_on_next));
    }
    #[test]fn multi_column_layout_fills_first_column_before_second(){
        let result=paginate(&[paragraph(1,12,12.0)],&[section(2)]).unwrap();
        assert!(result.pages[0].fragments.iter().any(|fragment|fragment.column_index==1));
    }
    #[test]fn page_break_before_starts_a_new_page(){
        let mut item=paragraph(1,1,12.0);item.page_break_before=true;
        let result=paginate(&[paragraph(2,1,12.0),item],&[section(1)]).unwrap();
        assert_eq!(result.page_count(),2);
    }
    #[test]fn page_break_after_starts_the_next_paragraph_on_a_new_page(){
        let mut first=paragraph(1,1,12.0);first.page_break_after=true;
        let result=paginate(&[first,paragraph(2,1,12.0)],&[section(1)]).unwrap();
        assert_eq!(result.page_count(),2);
    }
    #[test]fn keep_together_moves_a_paragraph_as_a_unit_when_possible(){
        let mut first=paragraph(1,10,12.0);first.keep_together=true;
        let result=paginate(&[paragraph(2,10,12.0),first],&[section(1)]).unwrap();
        assert!(result.fragments_for_paragraph(1).count()<=1);
    }
    #[test]fn page_number_styles_support_roman_and_alphabetic_labels(){
        assert_eq!(number_label(4,PageNumberStyle::UpperRoman),"IV");
        assert_eq!(number_label(27,PageNumberStyle::LowerLetter),"aa");
    }
    #[test]fn section_breaks_can_start_on_odd_or_even_pages(){
        let first=section(1);let mut second=section(1);second.id=2;second.start_paragraph=1;second.start=SectionStart::OddPage;
        let mut next=paragraph(2,1,12.0);next.section_id=2;
        let result=paginate(&[paragraph(1,1,12.0),next],&[first,second]).unwrap();
        assert_eq!(result.pages.last().unwrap().index%2,0);
    }
    #[test]fn paragraph_to_page_index_is_available(){
        let result=paginate(&[paragraph(1,40,12.0)],&[section(1)]).unwrap();
        assert_eq!(result.page_for_paragraph(0),Some(0));
    }
    #[test]fn rejects_unordered_sections_and_missing_section_ids(){
        let mut second=section(1);second.id=2;second.start_paragraph=0;
        assert_eq!(paginate(&[],&[section(1),second]),Err(PaginationError::InvalidSectionOrder));
        let mut item=paragraph(1,1,12.0);item.section_id=9;
        assert_eq!(paginate(&[item],&[section(1)]),Err(PaginationError::MissingSection));
    }
}