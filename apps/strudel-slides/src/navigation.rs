//! Slide sections, custom shows, hidden-slide navigation and sorter selection.
use crate::presentation::Presentation;
use std::collections::{BTreeSet,HashSet};
pub const MAX_SLIDE_SECTIONS:usize=256;
pub const MAX_CUSTOM_SHOWS:usize=128;
pub const MAX_CUSTOM_SHOW_SLIDES:usize=10_000;
pub const MAX_SORTER_COLUMNS:usize=20;
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct SlideSection{
    pub id:u64,
    pub name:String,
    pub color:String,
    pub collapsed:bool,
    pub slide_ids:Vec<u64>,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct CustomSlideShow{
    pub id:u64,
    pub name:String,
    pub slide_ids:Vec<u64>,
    pub loop_playback:bool,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum NavigationError{
    InvalidName,
    InvalidColor,
    DuplicateId,
    MissingSlide,
    MissingSection,
    TooManySections,
    TooManyShows,
    TooManySlides,
    DuplicateSlide,
    InvalidIndex,
    InvalidGeometry,
}
impl std::fmt::Display for NavigationError{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.write_str(match self{
            Self::InvalidName=>"section or show name is invalid",
            Self::InvalidColor=>"section color is invalid",
            Self::DuplicateId=>"section or show ID already exists",
            Self::MissingSlide=>"slide does not exist",
            Self::MissingSection=>"slide section does not exist",
            Self::TooManySections=>"presentation has too many sections",
            Self::TooManyShows=>"presentation has too many custom shows",
            Self::TooManySlides=>"custom show exceeds the slide limit",
            Self::DuplicateSlide=>"slide appears more than once",
            Self::InvalidIndex=>"slide index is invalid",
            Self::InvalidGeometry=>"slide sorter geometry is invalid",
        })
    }
}
impl std::error::Error for NavigationError{}
fn validate_name(name:&str)->Result<(),NavigationError>{
    if name.trim().is_empty()||name.len()>128{Err(NavigationError::InvalidName)}else{Ok(())}
}
fn validate_color(color:&str)->Result<(),NavigationError>{
    if color.len()!=7||!color.starts_with('#')||!color[1..].bytes().all(|byte|byte.is_ascii_hexdigit()){
        Err(NavigationError::InvalidColor)
    }else{Ok(())}
}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct SlideSectionManager{
    pub sections:Vec<SlideSection>,
    next_id:u64,
}
impl SlideSectionManager{
    pub fn create(&mut self,name:impl Into<String>,color:impl Into<String>)->Result<u64,NavigationError>{
        let name=name.into().trim().to_owned();let color=color.into();
        validate_name(&name)?;validate_color(&color)?;
        if self.sections.len()>=MAX_SLIDE_SECTIONS{return Err(NavigationError::TooManySections);}
        self.next_id=self.next_id.checked_add(1).ok_or(NavigationError::TooManySections)?;
        let id=self.next_id;
        self.sections.push(SlideSection{id,name,color,collapsed:false,slide_ids:Vec::new()});
        Ok(id)
    }
    pub fn get(&self,id:u64)->Option<&SlideSection>{self.sections.iter().find(|section|section.id==id)}
    pub fn rename(&mut self,id:u64,name:impl Into<String>)->Result<(),NavigationError>{
        let name=name.into().trim().to_owned();validate_name(&name)?;
        self.sections.iter_mut().find(|section|section.id==id).ok_or(NavigationError::MissingSection)?.name=name;
        Ok(())
    }
    pub fn set_collapsed(&mut self,id:u64,collapsed:bool)->Result<(),NavigationError>{
        self.sections.iter_mut().find(|section|section.id==id).ok_or(NavigationError::MissingSection)?.collapsed=collapsed;
        Ok(())
    }
    pub fn assign_slide(&mut self,section_id:u64,slide_id:u64,presentation:&Presentation)->Result<(),NavigationError>{
        if !presentation.slides.iter().any(|slide|slide.id==slide_id){return Err(NavigationError::MissingSlide);}
        let target_index=self.sections.iter().position(|section|section.id==section_id).ok_or(NavigationError::MissingSection)?;
        for section in &mut self.sections{section.slide_ids.retain(|id|*id!=slide_id);}
        self.sections[target_index].slide_ids.push(slide_id);
        Ok(())
    }
    pub fn remove_slide(&mut self,slide_id:u64){
        for section in &mut self.sections{section.slide_ids.retain(|id|*id!=slide_id);}
    }
    pub fn remove_section(&mut self,id:u64)->Option<SlideSection>{
        let index=self.sections.iter().position(|section|section.id==id)?;
        Some(self.sections.remove(index))
    }
    pub fn section_for_slide(&self,slide_id:u64)->Option<&SlideSection>{
        self.sections.iter().find(|section|section.slide_ids.contains(&slide_id))
    }
    pub fn validate(&self,presentation:&Presentation)->Result<(),NavigationError>{
        if self.sections.len()>MAX_SLIDE_SECTIONS{return Err(NavigationError::TooManySections);}
        let mut ids=HashSet::new();let mut assigned=HashSet::new();
        for section in &self.sections{
            validate_name(&section.name)?;validate_color(&section.color)?;
            if section.id==0||!ids.insert(section.id){return Err(NavigationError::DuplicateId);}
            for slide_id in &section.slide_ids{
                if !presentation.slides.iter().any(|slide|slide.id==*slide_id){return Err(NavigationError::MissingSlide);}
                if !assigned.insert(*slide_id){return Err(NavigationError::DuplicateSlide);}
            }
        }
        Ok(())
    }
}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct CustomShowRegistry{
    pub shows:Vec<CustomSlideShow>,
    next_id:u64,
}
impl CustomShowRegistry{
    pub fn create(&mut self,name:impl Into<String>,slide_ids:Vec<u64>,loop_playback:bool,presentation:&Presentation)->Result<u64,NavigationError>{
        let name=name.into().trim().to_owned();validate_name(&name)?;
        if self.shows.len()>=MAX_CUSTOM_SHOWS{return Err(NavigationError::TooManyShows);}
        if slide_ids.is_empty()||slide_ids.len()>MAX_CUSTOM_SHOW_SLIDES{return Err(NavigationError::TooManySlides);}
        let mut seen=HashSet::new();
        for id in &slide_ids{
            if !presentation.slides.iter().any(|slide|slide.id==*id){return Err(NavigationError::MissingSlide);}
            if !seen.insert(*id){return Err(NavigationError::DuplicateSlide);}
        }
        self.next_id=self.next_id.checked_add(1).ok_or(NavigationError::TooManyShows)?;
        let id=self.next_id;
        self.shows.push(CustomSlideShow{id,name,slide_ids,loop_playback});
        Ok(id)
    }
    pub fn get(&self,id:u64)->Option<&CustomSlideShow>{self.shows.iter().find(|show|show.id==id)}
    pub fn remove(&mut self,id:u64)->bool{let len=self.shows.len();self.shows.retain(|show|show.id!=id);len!=self.shows.len()}
    pub fn validate(&self,presentation:&Presentation)->Result<(),NavigationError>{
        let mut ids=HashSet::new();
        for show in &self.shows{
            validate_name(&show.name)?;
            if show.id==0||!ids.insert(show.id){return Err(NavigationError::DuplicateId);}
            if show.slide_ids.is_empty()||show.slide_ids.len()>MAX_CUSTOM_SHOW_SLIDES{return Err(NavigationError::TooManySlides);}
            let mut slides=HashSet::new();
            for id in &show.slide_ids{
                if !presentation.slides.iter().any(|slide|slide.id==*id){return Err(NavigationError::MissingSlide);}
                if !slides.insert(*id){return Err(NavigationError::DuplicateSlide);}
            }
        }
        Ok(())
    }
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct SlideNavigator{
    pub order:Vec<u64>,
    pub hidden:HashSet<u64>,
    pub position:usize,
    pub loop_playback:bool,
}
impl SlideNavigator{
    pub fn new(presentation:&Presentation)->Result<Self,NavigationError>{
        if presentation.slides.is_empty()||presentation.active_slide>=presentation.slides.len(){return Err(NavigationError::InvalidIndex);}
        Ok(Self{order:presentation.slides.iter().map(|slide|slide.id).collect(),hidden:HashSet::new(),position:presentation.active_slide,loop_playback:false})
    }
    pub fn current(&self)->Option<u64>{self.order.get(self.position).copied()}
    pub fn set_hidden(&mut self,slide_id:u64,hidden:bool)->Result<(),NavigationError>{
        if !self.order.contains(&slide_id){return Err(NavigationError::MissingSlide);}
        if hidden{self.hidden.insert(slide_id);}else{self.hidden.remove(&slide_id);}
        if self.current().is_some_and(|id|self.hidden.contains(&id)){self.next();}
        Ok(())
    }
    pub fn next(&mut self)->Option<u64>{
        if self.order.is_empty(){return None;}
        for step in 1..=self.order.len(){
            let candidate=self.position+step;
            if candidate<self.order.len(){if !self.hidden.contains(&self.order[candidate]){self.position=candidate;return self.current();}}
            else if self.loop_playback{
                let wrapped=candidate%self.order.len();
                if !self.hidden.contains(&self.order[wrapped]){self.position=wrapped;return self.current();}
            }else{break;}
        }
        None
    }
    pub fn previous(&mut self)->Option<u64>{
        if self.order.is_empty(){return None;}
        for step in 1..=self.order.len(){
            if step<=self.position{
                let candidate=self.position-step;
                if !self.hidden.contains(&self.order[candidate]){self.position=candidate;return self.current();}
            }else if self.loop_playback{
                let candidate=(self.position+self.order.len()-step%self.order.len())%self.order.len();
                if !self.hidden.contains(&self.order[candidate]){self.position=candidate;return self.current();}
            }else{break;}
        }
        None
    }
    pub fn jump_to(&mut self,slide_id:u64)->Result<(),NavigationError>{
        let index=self.order.iter().position(|id|*id==slide_id).ok_or(NavigationError::MissingSlide)?;
        self.position=index;Ok(())
    }
    pub fn use_custom_show(&mut self,show:&CustomSlideShow){
        self.order.clone_from(&show.slide_ids);self.position=0;self.loop_playback=show.loop_playback;
        self.hidden.retain(|id|self.order.contains(id));
    }
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct SorterViewport{pub x:f32,pub y:f32,pub width:f32,pub height:f32,pub thumbnail_width:f32,pub thumbnail_height:f32,pub gap:f32,pub columns:usize}
impl SorterViewport{
    pub fn validate(self)->Result<Self,NavigationError>{
        if [self.x,self.y,self.width,self.height,self.thumbnail_width,self.thumbnail_height,self.gap].iter().any(|value|!value.is_finite())
            ||self.width<=0.0||self.height<=0.0||self.thumbnail_width<=0.0||self.thumbnail_height<=0.0
            ||self.gap<0.0||self.columns==0||self.columns>MAX_SORTER_COLUMNS{
            return Err(NavigationError::InvalidGeometry);
        }
        Ok(self)
    }
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct ThumbnailRect{pub slide_id:u64,pub index:usize,pub x:f32,pub y:f32,pub width:f32,pub height:f32}
#[derive(Debug,Clone,PartialEq,Default)]
pub struct SlideSorterSelection{pub selected:BTreeSet<u64>,pub anchor:Option<u64>,pub focused:Option<u64>}
impl SlideSorterSelection{
    pub fn clear(&mut self){self.selected.clear();self.anchor=None;self.focused=None;}
    pub fn select(&mut self,id:u64,additive:bool){
        if !additive{self.selected.clear();}
        if additive&&self.selected.contains(&id){self.selected.remove(&id);}else{self.selected.insert(id);}
        self.anchor=Some(id);self.focused=Some(id);
    }
    pub fn select_range(&mut self,order:&[u64],id:u64){
        let Some(anchor)=self.anchor else{self.select(id,false);return;};
        let Some(first)=order.iter().position(|item|*item==anchor)else{self.select(id,false);return;};
        let Some(last)=order.iter().position(|item|*item==id)else{return;};
        self.selected.clear();
        for slide in &order[first.min(last)..=first.max(last)]{self.selected.insert(*slide);}
        self.focused=Some(id);
    }
    pub fn contains(&self,id:u64)->bool{self.selected.contains(&id)}
}
pub fn layout_thumbnails(slide_ids:&[u64],viewport:SorterViewport)->Result<Vec<ThumbnailRect>,NavigationError>{
    let viewport=viewport.validate()?;
    let mut output=Vec::with_capacity(slide_ids.len());
    let cell_width=viewport.thumbnail_width+viewport.gap;
    let cell_height=viewport.thumbnail_height+viewport.gap;
    for(index,id)in slide_ids.iter().enumerate(){
        let column=index%viewport.columns;
        let row=index/viewport.columns;
        let x=viewport.x+column as f32*cell_width;
        let y=viewport.y+row as f32*cell_height;
        output.push(ThumbnailRect{slide_id:*id,index,x,y,width:viewport.thumbnail_width,height:viewport.thumbnail_height});
    }
    Ok(output)
}
pub fn hit_test_thumbnail(rectangles:&[ThumbnailRect],x:f32,y:f32)->Option<u64>{
    rectangles.iter().find(|rect|x>=rect.x&&x<=rect.x+rect.width&&y>=rect.y&&y<=rect.y+rect.height).map(|rect|rect.slide_id)
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::presentation::Presentation;
    fn presentation()->Presentation{let mut p=Presentation::default();p.add_slide().unwrap();p.add_slide().unwrap();p}
    #[test]fn creates_sections_and_assigns_slides(){
        let p=presentation();let mut manager=SlideSectionManager::default();let id=manager.create("Introduction","#3366FF").unwrap();
        manager.assign_slide(id,p.slides[0].id,&p).unwrap();assert_eq!(manager.section_for_slide(p.slides[0].id).unwrap().name,"Introduction");
        assert!(manager.validate(&p).is_ok());
    }
    #[test]fn slide_can_only_belong_to_one_section(){
        let p=presentation();let mut manager=SlideSectionManager::default();let a=manager.create("A","#112233").unwrap();let b=manager.create("B","#445566").unwrap();
        manager.assign_slide(a,p.slides[0].id,&p).unwrap();manager.assign_slide(b,p.slides[0].id,&p).unwrap();
        assert_eq!(manager.section_for_slide(p.slides[0].id).unwrap().id,b);
        assert!(manager.validate(&p).is_ok());
    }
    #[test]fn validates_section_names_and_colors(){
        let mut manager=SlideSectionManager::default();assert_eq!(manager.create("","#112233"),Err(NavigationError::InvalidName));
        assert_eq!(manager.create("Valid","blue"),Err(NavigationError::InvalidColor));
    }
    #[test]fn custom_shows_preserve_order_and_validate_membership(){
        let p=presentation();let mut registry=CustomShowRegistry::default();
        let id=registry.create("Short",vec![p.slides[1].id,p.slides[0].id],false,&p).unwrap();
        assert_eq!(registry.get(id).unwrap().slide_ids[0],p.slides[1].id);assert!(registry.validate(&p).is_ok());
    }
    #[test]fn custom_shows_reject_duplicate_and_missing_slides(){
        let p=presentation();let mut registry=CustomShowRegistry::default();
        assert_eq!(registry.create("Duplicate",vec![p.slides[0].id,p.slides[0].id],false,&p),Err(NavigationError::DuplicateSlide));
        assert_eq!(registry.create("Missing",vec![999],false,&p),Err(NavigationError::MissingSlide));
    }
    #[test]fn navigator_skips_hidden_slides(){
        let p=presentation();let mut navigator=SlideNavigator::new(&p).unwrap();
        navigator.set_hidden(p.slides[1].id,true).unwrap();assert_eq!(navigator.next(),Some(p.slides[2].id));
    }
    #[test]fn navigator_wraps_only_when_looping(){
        let p=presentation();let mut navigator=SlideNavigator::new(&p).unwrap();
        assert!(navigator.next().is_some());assert!(navigator.next().is_none());
        navigator.loop_playback=true;assert_eq!(navigator.next(),Some(p.slides[0].id));
    }
    #[test]fn custom_show_replaces_navigation_order(){
        let p=presentation();let mut navigator=SlideNavigator::new(&p).unwrap();
        let show=CustomSlideShow{id:1,name:"Reverse".into(),slide_ids:vec![p.slides[2].id,p.slides[0].id],loop_playback:true};
        navigator.use_custom_show(&show);assert_eq!(navigator.current(),Some(p.slides[2].id));assert!(navigator.loop_playback);
    }
    #[test]fn slide_sorter_selection_supports_single_multi_and_ranges(){
        let p=presentation();let ids=p.slides.iter().map(|slide|slide.id).collect::<Vec<_>>();
        let mut selection=SlideSorterSelection::default();selection.select(ids[0],false);selection.select(ids[2],true);
        assert_eq!(selection.selected.len(),2);selection.select_range(&ids,ids[1]);assert_eq!(selection.selected.len(),2);
    }
    #[test]fn thumbnail_layout_and_hit_testing_are_deterministic(){
        let ids=vec![1,2,3,4,5];let viewport=SorterViewport{x:10.0,y:20.0,width:800.0,height:600.0,thumbnail_width:160.0,thumbnail_height:90.0,gap:20.0,columns:3};
        let rectangles=layout_thumbnails(&ids,viewport).unwrap();assert_eq!(rectangles[3].x,10.0);assert_eq!(rectangles[3].y,130.0);
        assert_eq!(hit_test_thumbnail(&rectangles,20.0,30.0),Some(1));
    }
    #[test]fn rejects_invalid_sorter_geometry(){
        let viewport=SorterViewport{x:0.0,y:0.0,width:0.0,height:100.0,thumbnail_width:100.0,thumbnail_height:60.0,gap:8.0,columns:2};
        assert_eq!(layout_thumbnails(&[1],viewport),Err(NavigationError::InvalidGeometry));
    }
}