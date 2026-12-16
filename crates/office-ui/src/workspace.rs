//! Serializable multi-panel workspace layout tree and adaptive geometry.
use serde::{Deserialize,Serialize};
use std::collections::{BTreeMap,HashSet};
pub const MAX_WORKSPACE_PANELS:usize=64;
pub const MAX_LAYOUT_DEPTH:usize=16;
pub const MIN_PANEL_SIZE:f32=120.0;
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Hash,Serialize,Deserialize)]
pub enum PanelId{Document,Navigation,Inspector,History,Outline,Comments,FormulaBar,SheetTabs,SlideStrip,Notes,Status,Properties,Assets,Search}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
pub enum SplitAxis{Horizontal,Vertical}
#[derive(Debug,Clone,Copy,PartialEq,Serialize,Deserialize)]
pub struct WorkspaceRect{pub x:f32,pub y:f32,pub width:f32,pub height:f32}
impl WorkspaceRect{
    pub fn validate(self)->Result<Self,WorkspaceError>{
        if [self.x,self.y,self.width,self.height].iter().any(|value|!value.is_finite())||self.width<0.0||self.height<0.0{Err(WorkspaceError::InvalidGeometry)}else{Ok(self)}
    }
}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub enum DockNode{
    Panel(PanelId),
    Tabs{active:usize,panels:Vec<PanelId>},
    Split{axis:SplitAxis,ratio:f32,first:Box<DockNode>,second:Box<DockNode>},
}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
pub enum WorkspacePreset{Standard,Focus,Review,Research}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct PanelPreference{pub visible:bool,pub collapsed:bool,pub preferred_size:f32}
impl Default for PanelPreference{fn default()->Self{Self{visible:true,collapsed:false,preferred_size:260.0}}}
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
pub struct WorkspaceLayout{pub version:u32,pub root:DockNode,pub panels:BTreeMap<PanelId,PanelPreference>,pub preset:WorkspacePreset}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum WorkspaceError{InvalidGeometry,InvalidRatio,DuplicatePanel,TooManyPanels,TooDeep,InvalidTabs,MissingPanel,InvalidPreference}
impl std::fmt::Display for WorkspaceError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidGeometry=>"workspace geometry is invalid",Self::InvalidRatio=>"split ratio is invalid",Self::DuplicatePanel=>"panel appears more than once",Self::TooManyPanels=>"workspace contains too many panels",Self::TooDeep=>"workspace layout tree is too deeply nested",Self::InvalidTabs=>"tab selection is invalid",Self::MissingPanel=>"panel is missing from the layout",Self::InvalidPreference=>"panel preference is invalid"})}}
impl std::error::Error for WorkspaceError{}
impl Default for WorkspaceLayout{
    fn default()->Self{
        Self{
            version:1,
            root:DockNode::Split{
                axis:SplitAxis::Horizontal,ratio:0.22,
                first:Box::new(DockNode::Panel(PanelId::Navigation)),
                second:Box::new(DockNode::Split{
                    axis:SplitAxis::Horizontal,ratio:0.76,
                    first:Box::new(DockNode::Panel(PanelId::Document)),
                    second:Box::new(DockNode::Panel(PanelId::Inspector)),
                }),
            },
            panels:BTreeMap::new(),
            preset:WorkspacePreset::Standard,
        }
    }
}
impl WorkspaceLayout{
    pub fn for_preset(preset:WorkspacePreset)->Self{
        let mut layout=Self::default();layout.preset=preset;
        match preset{
            WorkspacePreset::Standard=>{},
            WorkspacePreset::Focus=>{
                layout.root=DockNode::Panel(PanelId::Document);
                layout.panels.insert(PanelId::Navigation,PanelPreference{visible:false,..PanelPreference::default()});
                layout.panels.insert(PanelId::Inspector,PanelPreference{visible:false,..PanelPreference::default()});
            },
            WorkspacePreset::Review=>{
                layout.root=DockNode::Split{axis:SplitAxis::Horizontal,ratio:0.7,
                    first:Box::new(DockNode::Panel(PanelId::Document)),
                    second:Box::new(DockNode::Tabs{active:0,panels:vec![PanelId::Comments,PanelId::History]}),
                };
            },
            WorkspacePreset::Research=>{
                layout.root=DockNode::Split{axis:SplitAxis::Vertical,ratio:0.72,
                    first:Box::new(DockNode::Panel(PanelId::Document)),
                    second:Box::new(DockNode::Tabs{active:0,panels:vec![PanelId::Outline,PanelId::Search,PanelId::Assets]}),
                };
            },
        }
        layout
    }
    pub fn validate(&self)->Result<(),WorkspaceError>{
        if self.version!=1{return Err(WorkspaceError::InvalidPreference);}
        let mut seen=HashSet::new();let mut count=0usize;
        validate_node(&self.root,0,&mut seen,&mut count)?;
        if count>MAX_WORKSPACE_PANELS{return Err(WorkspaceError::TooManyPanels);}
        for preference in self.panels.values(){
            if !preference.preferred_size.is_finite()||!(MIN_PANEL_SIZE..=2_000.0).contains(&preference.preferred_size){return Err(WorkspaceError::InvalidPreference);}
        }
        Ok(())
    }
    pub fn set_visible(&mut self,panel:PanelId,visible:bool){
        self.panels.entry(panel).or_default().visible=visible;
    }
    pub fn is_visible(&self,panel:PanelId)->bool{
        self.panels.get(&panel).is_none_or(|preference|preference.visible)
    }
    pub fn set_preferred_size(&mut self,panel:PanelId,size:f32)->Result<(),WorkspaceError>{
        if !size.is_finite()||!(MIN_PANEL_SIZE..=2_000.0).contains(&size){return Err(WorkspaceError::InvalidPreference);}
        self.panels.entry(panel).or_default().preferred_size=size;Ok(())
    }
    pub fn compute_rectangles(&self,viewport:WorkspaceRect)->Result<BTreeMap<PanelId,WorkspaceRect>,WorkspaceError>{
        viewport.validate()?;self.validate()?;let mut output=BTreeMap::new();layout_node(&self.root,viewport,0,&self.panels,&mut output)?;Ok(output)
    }
    pub fn visible_panels(&self)->Vec<PanelId>{
        let mut panels=Vec::new();collect_panels(&self.root,&mut panels);
        panels.into_iter().filter(|panel|self.is_visible(*panel)).collect()
    }
}
fn validate_node(node:&DockNode,depth:usize,seen:&mut HashSet<PanelId>,count:&mut usize)->Result<(),WorkspaceError>{
    if depth>MAX_LAYOUT_DEPTH{return Err(WorkspaceError::TooDeep);}
    match node{
        DockNode::Panel(panel)=>{if !seen.insert(*panel){return Err(WorkspaceError::DuplicatePanel);}*count+=1;},
        DockNode::Tabs{active,panels}=>{
            if panels.is_empty()||*active>=panels.len(){return Err(WorkspaceError::InvalidTabs);}
            for panel in panels{if !seen.insert(*panel){return Err(WorkspaceError::DuplicatePanel);}*count+=1;}
        },
        DockNode::Split{ratio,first,second,..}=>{
            if !ratio.is_finite()||!(0.1..=0.9).contains(ratio){return Err(WorkspaceError::InvalidRatio);}
            validate_node(first,depth+1,seen,count)?;validate_node(second,depth+1,seen,count)?;
        },
    }
    if *count>MAX_WORKSPACE_PANELS{return Err(WorkspaceError::TooManyPanels);}Ok(())
}
fn collect_panels(node:&DockNode,output:&mut Vec<PanelId>){
    match node{
        DockNode::Panel(panel)=>output.push(*panel),
        DockNode::Tabs{panels,..}=>output.extend(panels),
        DockNode::Split{first,second,..}=>{collect_panels(first,output);collect_panels(second,output);}
    }
}
fn layout_node(node:&DockNode,rect:WorkspaceRect,depth:usize,preferences:&BTreeMap<PanelId,PanelPreference>,output:&mut BTreeMap<PanelId,WorkspaceRect>)->Result<(),WorkspaceError>{
    if depth>MAX_LAYOUT_DEPTH{return Err(WorkspaceError::TooDeep);}
    match node{
        DockNode::Panel(panel)=>{
            if preferences.get(panel).is_none_or(|preference|preference.visible){output.insert(*panel,rect);}
        },
        DockNode::Tabs{active,panels}=>{
            let panel=*panels.get(*active).ok_or(WorkspaceError::InvalidTabs)?;
            if preferences.get(&panel).is_none_or(|preference|preference.visible){output.insert(panel,rect);}
        },
        DockNode::Split{axis,ratio,first,second}=>{
            let size=match axis{SplitAxis::Horizontal=>rect.width,SplitAxis::Vertical=>rect.height};
            let split=size*ratio;
            let (a,b)=match axis{
                SplitAxis::Horizontal=>(
                    WorkspaceRect{width:split,..rect},
                    WorkspaceRect{x:rect.x+split,width:size-split,..rect},
                ),
                SplitAxis::Vertical=>(
                    WorkspaceRect{height:split,..rect},
                    WorkspaceRect{y:rect.y+split,height:size-split,..rect},
                ),
            };
            layout_node(first,a,depth+1,preferences,output)?;
            layout_node(second,b,depth+1,preferences,output)?;
        },
    }
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn default_layout_is_valid_and_has_three_panels(){
        let layout=WorkspaceLayout::default();assert!(layout.validate().is_ok());assert_eq!(layout.visible_panels().len(),3);
    }
    #[test]fn presets_expose_their_expected_panel_sets(){
        assert_eq!(WorkspaceLayout::for_preset(WorkspacePreset::Focus).visible_panels(),vec![PanelId::Document]);
        assert!(WorkspaceLayout::for_preset(WorkspacePreset::Review).visible_panels().contains(&PanelId::Comments));
        assert!(WorkspaceLayout::for_preset(WorkspacePreset::Research).visible_panels().contains(&PanelId::Assets));
    }
    #[test]fn computes_nested_split_rectangles(){
        let layout=WorkspaceLayout::default();
        let rects=layout.compute_rectangles(WorkspaceRect{x:0.0,y:0.0,width:1000.0,height:800.0}).unwrap();
        assert_eq!(rects[&PanelId::Navigation].width,220.0);
        assert_eq!(rects[&PanelId::Document].width,592.8);
    }
    #[test]fn rejects_duplicate_panels_and_invalid_ratios(){
        let mut layout=WorkspaceLayout::default();
        layout.root=DockNode::Tabs{active:0,panels:vec![PanelId::Document,PanelId::Document]};
        assert_eq!(layout.validate(),Err(WorkspaceError::DuplicatePanel));
        layout.root=DockNode::Split{axis:SplitAxis::Horizontal,ratio:0.99,first:Box::new(DockNode::Panel(PanelId::Document)),second:Box::new(DockNode::Panel(PanelId::Inspector))};
        assert_eq!(layout.validate(),Err(WorkspaceError::InvalidRatio));
    }
    #[test]fn hides_panels_without_mutating_the_layout_tree(){
        let mut layout=WorkspaceLayout::default();layout.set_visible(PanelId::Inspector,false);
        assert!(!layout.compute_rectangles(WorkspaceRect{x:0.0,y:0.0,width:1000.0,height:800.0}).unwrap().contains_key(&PanelId::Inspector));
        assert!(!layout.visible_panels().contains(&PanelId::Inspector));
    }
    #[test]fn validates_panel_preferred_sizes(){
        let mut layout=WorkspaceLayout::default();assert_eq!(layout.set_preferred_size(PanelId::Inspector,10.0),Err(WorkspaceError::InvalidPreference));
        layout.set_preferred_size(PanelId::Inspector,320.0).unwrap();assert_eq!(layout.panels[&PanelId::Inspector].preferred_size,320.0);
    }
    #[test]fn serializes_and_restores_workspace_layout(){
        let layout=WorkspaceLayout::for_preset(WorkspacePreset::Review);let json=serde_json::to_vec(&layout).unwrap();
        let restored:WorkspaceLayout=serde_json::from_slice(&json).unwrap();assert_eq!(restored,layout);
    }
}