//! Cross-module regression checks for StrudelSlides quality and timeline engines.
use super::accessibility::*;
use super::quality::*;
use super::theme_engine::*;
use super::timeline::*;

#[test]
fn timeline_replaces_keyframes_at_the_same_timestamp(){
 let mut timeline=Timeline::new(5_000).unwrap();
 let track=timeline.add_track(44,Property::Opacity).unwrap();
 timeline.insert_keyframe(track,Keyframe{at_ms:500,value:0.2,easing:Easing::Linear}).unwrap();
 timeline.insert_keyframe(track,Keyframe{at_ms:500,value:0.8,easing:Easing::Linear}).unwrap();
 assert_eq!(timeline.tracks().next().unwrap().keyframes.len(),1);
 assert_eq!(timeline.sample(track,500).unwrap(),Some(0.8));
}
#[test]
fn timeline_rejects_keyframes_beyond_duration(){
 let mut timeline=Timeline::new(1_000).unwrap();
 let track=timeline.add_track(1,Property::X).unwrap();
 assert_eq!(timeline.insert_keyframe(track,Keyframe{at_ms:1_001,value:10.0,easing:Easing::Linear}),Err(TimelineError::InvalidValue));
}
#[test]
fn timeline_disabling_track_removes_its_sample(){
 let mut timeline=Timeline::new(100).unwrap();
 let track=timeline.add_track(1,Property::X).unwrap();
 timeline.insert_keyframe(track,Keyframe{at_ms:0,value:1.0,easing:Easing::Linear}).unwrap();
 timeline.set_enabled(track,false).unwrap();
 assert_eq!(timeline.sample(track,0).unwrap(),None);
}
#[test]
fn playback_stops_at_end_without_loop(){
 let mut playback=PlaybackState{position_ms:90,playing:true,loop_start:None,loop_end:None};
 playback.advance(20,100);
 assert_eq!(playback.position_ms,100);
 assert!(!playback.playing);
}
#[test]
fn accessibility_focus_skips_decorative_items(){
 let mut tree=AccessibilityTree::default();
 tree.insert(AccessibleObject{id:AccessibleId(1),role:AccessibleRole::Image,name:String::new(),description:String::new(),decorative:true,focusable:true,live_region:LiveRegion::Off,parent:None}).unwrap();
 tree.insert(AccessibleObject{id:AccessibleId(2),role:AccessibleRole::Control,name:"Next".into(),description:String::new(),decorative:false,focusable:true,live_region:LiveRegion::Off,parent:None}).unwrap();
 assert_eq!(tree.focus_order().count(),1);
 assert_eq!(tree.next_focus(None,false),Some(AccessibleId(2)));
}
#[test]
fn accessibility_tree_rejects_missing_parent(){
 let mut tree=AccessibilityTree::default();
 let child=AccessibleObject{id:AccessibleId(2),role:AccessibleRole::Text,name:"Child".into(),description:String::new(),decorative:false,focusable:false,live_region:LiveRegion::Off,parent:Some(AccessibleId(1))};
 assert_eq!(tree.insert(child),Err(AccessibilityError::MissingParent));
}
#[test]
fn quality_report_flags_low_contrast(){
 let foreground=Color{red:130,green:130,blue:130,alpha:255};
 let background=Color{red:255,green:255,blue:255,alpha:255};
 let deck=DeckSummary{width:100.0,height:100.0,slides:vec![SlideSummary{id:1,title:"Title".into(),notes:String::new(),duration_seconds:None,objects:vec![TextObject{id:1,text:"Content".into(),font_size_pt:20.0,has_alt_text:true,bounds:Rect{x:0.0,y:0.0,width:50.0,height:50.0},foreground,background}]}]};
 let issues=inspect(&deck,&QualityOptions::default()).unwrap();
 assert!(issues.iter().any(|issue|issue.code==IssueCode::LowContrast));
}
#[test]
fn rehearsal_plan_uses_manual_timing_when_present(){
 let deck=DeckSummary{width:100.0,height:100.0,slides:vec![SlideSummary{id:9,title:"One".into(),notes:"A few words".into(),objects:vec![],duration_seconds:Some(45)}]};
 let plan=rehearsal_plan(&deck,130,true).unwrap();
 assert_eq!(plan.total_seconds,45);
}
#[test]
fn theme_rejects_invalid_spacing(){
 let mut theme=standard_theme();
 theme.spacing_unit=0;
 assert_eq!(theme.validate(),Err(ThemeError::InvalidSpacing));
}
#[test]
fn theme_layout_catalog_checks_master_references(){
 let mut catalog=LayoutCatalog::default();
 catalog.insert(SlideLayout{id:1,name:"Child".into(),elements:vec![],master_id:Some(99)}).unwrap();
 assert_eq!(catalog.validate_masters(),Err(ThemeError::MissingToken));
}
#[test]
fn color_interpolation_preserves_endpoints(){
 assert_eq!(interpolate_color([10,20,30,40],[100,110,120,130],0.0),[10,20,30,40]);
 assert_eq!(interpolate_color([10,20,30,40],[100,110,120,130],1.0),[100,110,120,130]);
}
