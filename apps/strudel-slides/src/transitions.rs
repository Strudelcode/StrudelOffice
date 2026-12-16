//! Deterministic slide transitions, object keyframes and playback clocks.
use crate::presentation::Presentation;
pub const MAX_TRANSITION_MS:u32=10_000;
pub const MAX_ANIMATIONS_PER_SLIDE:usize=256;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum Easing{Linear,EaseIn,EaseOut,EaseInOut,Step}
impl Easing{pub fn sample(self,t:f32)->f32{let t=t.clamp(0.0,1.0);match self{Self::Linear=>t,Self::EaseIn=>t*t,Self::EaseOut=>1.0-(1.0-t)*(1.0-t),Self::EaseInOut=>if t<0.5{2.0*t*t}else{1.0-(-2.0*t+2.0).powi(2)/2.0},Self::Step=>if t>=1.0{1.0}else{0.0}}}}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum TransitionKind{None,Fade,SlideLeft,SlideRight,SlideUp,SlideDown,Zoom,Reveal}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct SlideTransition{pub kind:TransitionKind,pub duration_ms:u32,pub easing:Easing}
impl Default for SlideTransition{fn default()->Self{Self{kind:TransitionKind::Fade,duration_ms:350,easing:Easing::EaseInOut}}}
#[derive(Debug,Clone,Copy,PartialEq)]pub struct TransitionFrame{pub progress:f32,pub opacity:f32,pub scale:f32,pub offset_x:f32,pub offset_y:f32,pub reveal:f32,pub finished:bool}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum TimelineError{DurationLimit,TooManyAnimations,InvalidKeyframes,MissingObject,InvalidValue}
impl std::fmt::Display for TimelineError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::DurationLimit=>"animation duration exceeds supported limit",Self::TooManyAnimations=>"slide has too many animations",Self::InvalidKeyframes=>"keyframes must be ordered and bounded",Self::MissingObject=>"animation references a missing object",Self::InvalidValue=>"animation contains a non-finite value"})}}
impl std::error::Error for TimelineError{}
impl SlideTransition{
 pub fn validate(self)->Result<Self,TimelineError>{if self.duration_ms>MAX_TRANSITION_MS{Err(TimelineError::DurationLimit)}else{Ok(self)}}
 pub fn sample(self,elapsed_ms:u64)->TransitionFrame{let duration=self.duration_ms.max(1) as f32;let raw=(elapsed_ms as f32/duration).clamp(0.0,1.0);let progress=self.easing.sample(raw);let offset=1.0-progress;let(x,y)=match self.kind{TransitionKind::SlideLeft=>(-offset,0.0),TransitionKind::SlideRight=>(offset,0.0),TransitionKind::SlideUp=>(0.0,-offset),TransitionKind::SlideDown=>(0.0,offset),_=>(0.0,0.0)};TransitionFrame{progress,opacity:if self.kind==TransitionKind::Fade{progress}else{1.0},scale:if self.kind==TransitionKind::Zoom{0.85+0.15*progress}else{1.0},offset_x:x,offset_y:y,reveal:if self.kind==TransitionKind::Reveal{progress}else{1.0},finished:raw>=1.0}}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum AnimationProperty{Opacity,PositionX,PositionY,Scale,Rotation}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum AnimationFill{None,Backwards,Forwards,Both}
#[derive(Debug,Clone,Copy,PartialEq)]pub struct Keyframe{pub time_ms:u32,pub value:f32,pub easing:Easing}
#[derive(Debug,Clone,PartialEq)]pub struct ObjectAnimation{pub object_id:u64,pub property:AnimationProperty,pub delay_ms:u32,pub duration_ms:u32,pub fill:AnimationFill,pub keyframes:Vec<Keyframe>}
impl ObjectAnimation{
 pub fn validate(&self)->Result<(),TimelineError>{if self.duration_ms>MAX_TRANSITION_MS||self.delay_ms>MAX_TRANSITION_MS{return Err(TimelineError::DurationLimit);}if self.keyframes.len()<2||self.keyframes.len()>64{return Err(TimelineError::InvalidKeyframes);}if self.keyframes[0].time_ms!=0||self.keyframes.last().is_some_and(|frame|frame.time_ms>self.duration_ms){return Err(TimelineError::InvalidKeyframes);}let mut previous=None;for frame in &self.keyframes{if !frame.value.is_finite(){return Err(TimelineError::InvalidValue);}if previous.is_some_and(|time|time>=frame.time_ms){return Err(TimelineError::InvalidKeyframes);}previous=Some(frame.time_ms);}Ok(())}
 pub fn sample(&self,elapsed_ms:u64)->Result<Option<f32>,TimelineError>{self.validate()?;let start=self.delay_ms as u64;if elapsed_ms<start{return Ok(match self.fill{AnimationFill::Backwards|AnimationFill::Both=>Some(self.keyframes[0].value),_=>None});}let local=(elapsed_ms-start).min(self.duration_ms as u64) as u32;let last=self.duration_ms;if elapsed_ms-start>last as u64&&!matches!(self.fill,AnimationFill::Forwards|AnimationFill::Both){return Ok(None);}let pair=self.keyframes.windows(2).find(|pair|local<=pair[1].time_ms).unwrap_or(&self.keyframes[self.keyframes.len()-2..]);let left=pair[0];let right=pair[1];let span=(right.time_ms-left.time_ms).max(1) as f32;let progress=right.easing.sample(local.saturating_sub(left.time_ms) as f32/span);Ok(Some(left.value+(right.value-left.value)*progress))}
}
#[derive(Debug,Clone,PartialEq,Default)]pub struct SlideTimeline{pub transition:SlideTransition,pub animations:Vec<ObjectAnimation>,pub loop_playback:bool}
impl SlideTimeline{
 pub fn validate_for(&self,presentation:&Presentation,slide_index:usize)->Result<(),TimelineError>{self.transition.validate()?;if self.animations.len()>MAX_ANIMATIONS_PER_SLIDE{return Err(TimelineError::TooManyAnimations);}let slide=presentation.slides.get(slide_index).ok_or(TimelineError::MissingObject)?;for animation in &self.animations{animation.validate()?;if !slide.objects.iter().any(|object|object.id==animation.object_id){return Err(TimelineError::MissingObject);}}Ok(())}
 pub fn total_duration_ms(&self)->u64{self.animations.iter().map(|animation|animation.delay_ms as u64+animation.duration_ms as u64).max().unwrap_or(0).max(self.transition.duration_ms as u64)}
 pub fn sample(&self,object_id:u64,property:AnimationProperty,elapsed_ms:u64)->Result<Option<f32>,TimelineError>{let mut result=None;for animation in self.animations.iter().filter(|item|item.object_id==object_id&&item.property==property){if let Some(value)=animation.sample(elapsed_ms)?{result=Some(value);}}Ok(result)}
 pub fn animated_object_count(&self)->usize{let mut ids=Vec::new();for animation in &self.animations{if !ids.contains(&animation.object_id){ids.push(animation.object_id);}}ids.len()}
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum PlaybackState{Stopped,Playing,Paused,Finished}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct PlaybackClock{state:PlaybackState,elapsed_ms:u64,loop_playback:bool}
impl Default for PlaybackClock{fn default()->Self{Self{state:PlaybackState::Stopped,elapsed_ms:0,loop_playback:false}}}
impl PlaybackClock{
 pub fn state(self)->PlaybackState{self.state}pub fn elapsed_ms(self)->u64{self.elapsed_ms}
 pub fn start(&mut self,loop_playback:bool){self.state=PlaybackState::Playing;self.elapsed_ms=0;self.loop_playback=loop_playback;}
 pub fn pause(&mut self){if self.state==PlaybackState::Playing{self.state=PlaybackState::Paused;}}
 pub fn resume(&mut self){if self.state==PlaybackState::Paused{self.state=PlaybackState::Playing;}}
 pub fn stop(&mut self){self.state=PlaybackState::Stopped;self.elapsed_ms=0;}
 pub fn advance(&mut self,delta_ms:u64,duration_ms:u64){if self.state!=PlaybackState::Playing{return;}self.elapsed_ms=self.elapsed_ms.saturating_add(delta_ms);if duration_ms==0||self.elapsed_ms>=duration_ms{if self.loop_playback&&duration_ms>0{self.elapsed_ms%=duration_ms;}else{self.elapsed_ms=duration_ms;self.state=PlaybackState::Finished;}}}
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn easing_curves_are_clamped_and_monotonic(){for e in [Easing::Linear,Easing::EaseIn,Easing::EaseOut,Easing::EaseInOut,Easing::Step]{let v=(0..=100).map(|i|e.sample(i as f32/100.0)).collect::<Vec<_>>();assert_eq!(v[0],0.0);assert_eq!(*v.last().unwrap(),1.0);assert!(v.windows(2).all(|p|p[0]<=p[1]));}}
 #[test]fn fade_finishes_at_full_opacity(){let t=SlideTransition::default();assert_eq!(t.sample(t.duration_ms as u64).opacity,1.0);assert!(t.sample(10000).finished);}
 #[test]fn slide_transition_offsets_reach_zero(){let t=SlideTransition{kind:TransitionKind::SlideLeft,duration_ms:100,easing:Easing::Linear};assert_eq!(t.sample(0).offset_x,-1.0);assert_eq!(t.sample(100).offset_x,0.0);}
 #[test]fn zoom_transition_has_a_bounded_scale(){let t=SlideTransition{kind:TransitionKind::Zoom,duration_ms:100,easing:Easing::Linear};assert_eq!(t.sample(0).scale,0.85);assert_eq!(t.sample(100).scale,1.0);}
 #[test]fn transition_duration_is_bounded(){assert_eq!(SlideTransition{duration_ms:MAX_TRANSITION_MS+1,..SlideTransition::default()}.validate(),Err(TimelineError::DurationLimit));}
 fn animation()->ObjectAnimation{ObjectAnimation{object_id:1,property:AnimationProperty::Opacity,delay_ms:100,duration_ms:400,fill:AnimationFill::Both,keyframes:vec![Keyframe{time_ms:0,value:0.0,easing:Easing::Linear},Keyframe{time_ms:200,value:0.5,easing:Easing::EaseInOut},Keyframe{time_ms:400,value:1.0,easing:Easing::Linear}]}}
 #[test]fn keyframes_interpolate_and_honor_delay(){let a=animation();assert_eq!(a.sample(100).unwrap(),Some(0.0));assert_eq!(a.sample(300).unwrap(),Some(0.5));assert_eq!(a.sample(500).unwrap(),Some(1.0));}
 #[test]fn fill_mode_controls_before_and_after_playback(){let mut a=animation();a.fill=AnimationFill::None;assert_eq!(a.sample(0).unwrap(),None);assert_eq!(a.sample(600).unwrap(),None);a.fill=AnimationFill::Forwards;assert_eq!(a.sample(600).unwrap(),Some(1.0));}
 #[test]fn invalid_keyframe_order_is_rejected(){let mut a=animation();a.keyframes.swap(0,1);assert_eq!(a.validate(),Err(TimelineError::InvalidKeyframes));}
 #[test]fn non_finite_keyframe_values_are_rejected(){let mut a=animation();a.keyframes[0].value=f32::NAN;assert_eq!(a.validate(),Err(TimelineError::InvalidValue));}
 #[test]fn playback_clock_pauses_without_advancing(){let mut c=PlaybackClock::default();c.start(false);c.advance(100,1000);c.pause();c.advance(500,1000);assert_eq!(c.elapsed_ms(),100);c.resume();c.advance(200,1000);assert_eq!(c.elapsed_ms(),300);}
 #[test]fn playback_clock_finishes_or_loops(){let mut c=PlaybackClock::default();c.start(false);c.advance(150,100);assert_eq!(c.state(),PlaybackState::Finished);assert_eq!(c.elapsed_ms(),100);c.start(true);c.advance(250,100);assert_eq!(c.elapsed_ms(),50);assert_eq!(c.state(),PlaybackState::Playing);}
 #[test]fn timeline_duration_includes_animation_delay(){let t=SlideTimeline{transition:SlideTransition::default(),animations:vec![animation()],loop_playback:false};assert_eq!(t.total_duration_ms(),500);}
}
