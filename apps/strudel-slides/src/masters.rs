//! Reusable slide masters, layouts and semantic placeholders.
use crate::presentation::{Presentation,Rect,Size,Slide,SlideObject};
pub const MAX_MASTERS:usize=128;
pub const MAX_LAYOUTS_PER_MASTER:usize=64;
pub const MAX_PLACEHOLDERS_PER_LAYOUT:usize=64;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum PlaceholderKind{Title,Subtitle,Body,Footer,Date,SlideNumber,Image,Chart}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum PlaceholderFit{Contain,Cover,Stretch}
#[derive(Debug,Clone,PartialEq)]
pub struct Placeholder{
    pub id:u64,
    pub kind:PlaceholderKind,
    pub bounds:Rect,
    pub prompt:String,
    pub required:bool,
    pub fit:PlaceholderFit,
}
#[derive(Debug,Clone,PartialEq)]
pub struct SlideLayout{
    pub id:u64,
    pub name:String,
    pub placeholders:Vec<Placeholder>,
}
#[derive(Debug,Clone,PartialEq)]
pub struct MasterTheme{
    pub name:String,
    pub background:String,
    pub foreground:String,
    pub accent:String,
    pub secondary:String,
    pub font_heading:String,
    pub font_body:String,
}
impl Default for MasterTheme{
    fn default()->Self{
        Self{
            name:"Strudel".into(),
            background:"#FFFFFF".into(),
            foreground:"#20232A".into(),
            accent:"#704EE1".into(),
            secondary:"#8B91A1".into(),
            font_heading:"Arial".into(),
            font_body:"Arial".into(),
        }
    }
}
#[derive(Debug,Clone,PartialEq)]
pub struct SlideMaster{
    pub id:u64,
    pub name:String,
    pub theme:MasterTheme,
    pub layouts:Vec<SlideLayout>,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum MasterError{
    InvalidName,
    InvalidColor,
    InvalidGeometry,
    DuplicateId,
    MissingLayout,
    ResourceLimit,
    SlideNotEmpty,
}
impl std::fmt::Display for MasterError{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.write_str(match self{
            Self::InvalidName=>"master or layout name is invalid",
            Self::InvalidColor=>"master theme color must use #RRGGBB",
            Self::InvalidGeometry=>"placeholder geometry is invalid",
            Self::DuplicateId=>"master, layout or placeholder ID is duplicated",
            Self::MissingLayout=>"slide layout does not exist",
            Self::ResourceLimit=>"master exceeds configured limits",
            Self::SlideNotEmpty=>"a layout can only be applied to an empty slide",
        })
    }
}
impl std::error::Error for MasterError{}
fn color(value:&str)->bool{value.len()==7&&value.starts_with('#')&&value[1..].bytes().all(|byte|byte.is_ascii_hexdigit())}
impl MasterTheme{
    pub fn validate(&self)->Result<(),MasterError>{
        if !color(&self.background)||!color(&self.foreground)||!color(&self.accent)||!color(&self.secondary){return Err(MasterError::InvalidColor);}
        if self.name.trim().is_empty()||self.name.len()>128||self.font_heading.len()>128||self.font_body.len()>128{return Err(MasterError::InvalidName);}
        Ok(())
    }
}
impl Placeholder{
    pub fn validate(&self,page:Size)->Result<(),MasterError>{
        self.bounds.validate().map_err(|_|MasterError::InvalidGeometry)?;
        if self.id==0||self.prompt.len()>512||self.bounds.x<0.0||self.bounds.y<0.0
            ||self.bounds.x+self.bounds.width>page.width||self.bounds.y+self.bounds.height>page.height{
            return Err(MasterError::InvalidGeometry);
        }
        Ok(())
    }
}
impl SlideLayout{
    pub fn validate(&self,page:Size)->Result<(),MasterError>{
        if self.id==0||self.name.trim().is_empty()||self.name.len()>128{return Err(MasterError::InvalidName);}
        if self.placeholders.len()>MAX_PLACEHOLDERS_PER_LAYOUT{return Err(MasterError::ResourceLimit);}
        let mut ids=Vec::new();
        for placeholder in &self.placeholders{
            placeholder.validate(page)?;
            if ids.contains(&placeholder.id){return Err(MasterError::DuplicateId);}
            ids.push(placeholder.id);
        }
        Ok(())
    }
}
impl SlideMaster{
    pub fn validate(&self,page:Size)->Result<(),MasterError>{
        if self.id==0||self.name.trim().is_empty()||self.name.len()>128{return Err(MasterError::InvalidName);}
        self.theme.validate()?;
        if self.layouts.is_empty()||self.layouts.len()>MAX_LAYOUTS_PER_MASTER{return Err(MasterError::ResourceLimit);}
        let mut ids=Vec::new();
        for layout in &self.layouts{
            layout.validate(page)?;
            if ids.contains(&layout.id){return Err(MasterError::DuplicateId);}
            ids.push(layout.id);
        }
        Ok(())
    }
    pub fn layout(&self,id:u64)->Option<&SlideLayout>{self.layouts.iter().find(|layout|layout.id==id)}
    pub fn apply_layout(&self,slide:&mut Slide,layout_id:u64,page:Size)->Result<(),MasterError>{
        if !slide.objects.is_empty(){return Err(MasterError::SlideNotEmpty);}
        let layout=self.layout(layout_id).ok_or(MasterError::MissingLayout)?;
        layout.validate(page)?;
        slide.background=self.theme.background.clone();
        for placeholder in &layout.placeholders{
            let object=match placeholder.kind{
                PlaceholderKind::Title=>SlideObject::TextBox{text:placeholder.prompt.clone(),font_size:34.0,bold:true,italic:false},
                PlaceholderKind::Subtitle=>SlideObject::TextBox{text:placeholder.prompt.clone(),font_size:22.0,bold:false,italic:false},
                PlaceholderKind::Body=>SlideObject::TextBox{text:placeholder.prompt.clone(),font_size:18.0,bold:false,italic:false},
                PlaceholderKind::Footer|PlaceholderKind::Date|PlaceholderKind::SlideNumber=>SlideObject::TextBox{text:placeholder.prompt.clone(),font_size:12.0,bold:false,italic:false},
                PlaceholderKind::Image=>SlideObject::Image{source:String::new(),alt_text:placeholder.prompt.clone()},
                PlaceholderKind::Chart=>SlideObject::Rectangle{fill:"#F4F4F8".into(),outline:self.theme.secondary.clone(),outline_width:1.0},
            };
            slide.add_object(placeholder.bounds,object).map_err(|_|MasterError::ResourceLimit)?;
        }
        Ok(())
    }
}
#[derive(Debug,Clone,PartialEq,Default)]
pub struct MasterRegistry{pub masters:Vec<SlideMaster>}
impl MasterRegistry{
    pub fn add(&mut self,master:SlideMaster,page:Size)->Result<(),MasterError>{
        master.validate(page)?;
        if self.masters.len()>=MAX_MASTERS{return Err(MasterError::ResourceLimit);}
        if self.masters.iter().any(|item|item.id==master.id){return Err(MasterError::DuplicateId);}
        self.masters.push(master);Ok(())
    }
    pub fn get(&self,id:u64)->Option<&SlideMaster>{self.masters.iter().find(|master|master.id==id)}
    pub fn remove(&mut self,id:u64)->bool{let len=self.masters.len();self.masters.retain(|master|master.id!=id);len!=self.masters.len()}
}
pub fn default_title_content_layout()->SlideMaster{
    let title=Placeholder{id:1,kind:PlaceholderKind::Title,bounds:Rect{x:72.0,y:80.0,width:1100.0,height:100.0},prompt:"Presentation title".into(),required:true,fit:PlaceholderFit::Contain};
    let body=Placeholder{id:2,kind:PlaceholderKind::Body,bounds:Rect{x:80.0,y:220.0,width:1080.0,height:400.0},prompt:"Add your content".into(),required:false,fit:PlaceholderFit::Contain};
    SlideMaster{id:1,name:"Strudel default".into(),theme:MasterTheme::default(),layouts:vec![SlideLayout{id:1,name:"Title and content".into(),placeholders:vec![title,body]}]}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn validates_default_master_and_layout(){
        let master=default_title_content_layout();
        assert!(master.validate(Size::default()).is_ok());
    }
    #[test]
    fn rejects_duplicate_layout_and_placeholder_ids(){
        let mut master=default_title_content_layout();
        master.layouts[0].placeholders.push(master.layouts[0].placeholders[0].clone());
        assert_eq!(master.validate(Size::default()),Err(MasterError::DuplicateId));
    }
    #[test]
    fn rejects_theme_colors_that_are_not_hex(){
        let mut theme=MasterTheme::default();
        theme.accent="purple".into();
        assert_eq!(theme.validate(),Err(MasterError::InvalidColor));
    }
    #[test]
    fn registry_rejects_duplicate_master_ids(){
        let mut registry=MasterRegistry::default();
        let master=default_title_content_layout();
        registry.add(master.clone(),Size::default()).unwrap();
        assert_eq!(registry.add(master,Size::default()),Err(MasterError::DuplicateId));
    }
    #[test]
    fn layout_applies_placeholders_to_an_empty_slide(){
        let master=default_title_content_layout();
        let mut slide=Slide::blank(1);
        master.apply_layout(&mut slide,1,Size::default()).unwrap();
        assert_eq!(slide.objects.len(),2);
        assert_eq!(slide.background,"#FFFFFF");
    }
    #[test]
    fn layout_cannot_overwrite_existing_slide_objects(){
        let master=default_title_content_layout();
        let mut slide=Slide::blank(1);
        slide.add_object(Rect{x:0.0,y:0.0,width:10.0,height:10.0},SlideObject::Rectangle{fill:"#fff".into(),outline:"#000".into(),outline_width:1.0}).unwrap();
        assert_eq!(master.apply_layout(&mut slide,1,Size::default()),Err(MasterError::SlideNotEmpty));
    }
    #[test]
    fn rejects_placeholders_outside_the_slide_canvas(){
        let mut master=default_title_content_layout();
        master.layouts[0].placeholders[0].bounds.x=2_000.0;
        assert_eq!(master.validate(Size::default()),Err(MasterError::InvalidGeometry));
    }
}
