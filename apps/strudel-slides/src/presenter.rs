//! Presenter-mode session state, speaker cues and slide timing.
use crate::presentation::Presentation;
use crate::transitions::{PlaybackClock,PlaybackState,SlideTimeline};
pub const MAX_CUES_PER_SLIDE:usize=256;
pub const MAX_NOTE_BYTES:usize=1*1024*1024;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum AdvanceMode{Manual,Timed}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum PresenterScreen{Audience,Presenter,Windowed}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct PresenterOptions{
    pub screen:PresenterScreen,
    pub advance_mode:AdvanceMode,
    pub show_notes:bool,
    pub show_clock:bool,
    pub show_next_slide:bool,
    pub loop_playback:bool,
}
impl Default for PresenterOptions{
    fn default()->Self{
        Self{
            screen:PresenterScreen::Audience,
            advance_mode:AdvanceMode::Manual,
            show_notes:true,
            show_clock:true,
            show_next_slide:true,
            loop_playback:false,
        }
    }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct SlideTiming{pub duration_ms:u64,pub transition_ms:u32}
impl Default for SlideTiming{fn default()->Self{Self{duration_ms:30_000,transition_ms:350}}}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum CueKind{Reminder,TimeCheck,Advance,Highlight}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct SpeakerCue{
    pub id:u64,
    pub at_ms:u64,
    pub kind:CueKind,
    pub message:String,
    pub completed:bool,
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct NoteParagraph{
    pub text:String,
    pub bullet:bool,
    pub level:u8,
}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct SpeakerNotes{pub paragraphs:Vec<NoteParagraph>,pub cues:Vec<SpeakerCue>}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum PresenterError{InvalidSlide,InvalidTiming,TooManyCues,NoteTooLong,InvalidCue}
impl std::fmt::Display for PresenterError{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.write_str(match self{
            Self::InvalidSlide=>"presenter slide index is invalid",
            Self::InvalidTiming=>"slide timing is outside supported bounds",
            Self::TooManyCues=>"speaker notes contain too many cues",
            Self::NoteTooLong=>"speaker notes exceed the supported length",
            Self::InvalidCue=>"speaker cue is invalid",
        })
    }
}
impl std::error::Error for PresenterError{}
impl SpeakerNotes{
    pub fn parse(markdown:&str)->Result<Self,PresenterError>{
        if markdown.len()>MAX_NOTE_BYTES{return Err(PresenterError::NoteTooLong);}
        let mut notes=Self::default();
        for line in markdown.lines(){
            let trimmed=line.trim();
            if trimmed.is_empty(){continue;}
            if let Some((time,message))=parse_cue(trimmed){
                if notes.cues.len()>=MAX_CUES_PER_SLIDE{return Err(PresenterError::TooManyCues);}
                let id=notes.cues.len() as u64+1;
                notes.cues.push(SpeakerCue{id,at_ms:time,kind:CueKind::Reminder,message,completed:false});
                continue;
            }
            let leading=line.chars().take_while(|character|*character==' ').count();
            let content=trimmed.trim_start_matches(|character|character=='-'||character=='*'||character=='•').trim();
            let bullet=content.len()!=trimmed.len()||trimmed.starts_with("- ")||trimmed.starts_with("* ");
            notes.paragraphs.push(NoteParagraph{text:content.to_owned(),bullet,level:(leading/2).min(8) as u8});
        }
        Ok(notes)
    }
    pub fn plain_text(&self)->String{
        let mut output=String::new();
        for paragraph in &self.paragraphs{
            if paragraph.bullet{output.push_str(&"  ".repeat(paragraph.level as usize));output.push_str("• ");}
            output.push_str(&paragraph.text);output.push('\n');
        }
        output
    }
    pub fn next_pending_cue(&self,elapsed_ms:u64)->Option<&SpeakerCue>{
        self.cues.iter().find(|cue|!cue.completed&&cue.at_ms>=elapsed_ms)
    }
    pub fn mark_cue_completed(&mut self,id:u64)->Result<(),PresenterError>{
        let cue=self.cues.iter_mut().find(|cue|cue.id==id).ok_or(PresenterError::InvalidCue)?;
        cue.completed=true;Ok(())
    }
}
fn parse_cue(line:&str)->Option<(u64,&str)>{
    let rest=line.strip_prefix("[cue:")?.strip_suffix(']')?;
    let mut parts=rest.trim().splitn(2,char::is_whitespace);
    let time=parts.next()?;
    let message=parts.next()?.trim();
    if message.is_empty(){return None;}
    let mut pieces=time.split(':');
    let minutes=pieces.next()?.parse::<u64>().ok()?;
    let seconds=pieces.next()?.parse::<u64>().ok()?;
    if pieces.next().is_some()||seconds>=60{return None;}
    Some(((minutes*60+seconds)*1000,message))
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct PresenterSnapshot{
    pub slide_index:usize,
    pub slide_count:usize,
    pub elapsed_ms:u64,
    pub remaining_ms:Option<u64>,
    pub progress_percent:u8,
    pub notes:String,
    pub next_slide_title:Option<String>,
    pub state:PlaybackState,
}
#[derive(Debug,Clone,PartialEq)]
pub struct PresenterSession{
    pub options:PresenterOptions,
    pub order:Vec<usize>,
    pub current_position:usize,
    pub clock:PlaybackClock,
    pub timings:Vec<SlideTiming>,
    pub timelines:Vec<SlideTimeline>,
    pub notes:Vec<SpeakerNotes>,
    pub started:bool,
}
impl PresenterSession{
    pub fn new(presentation:&Presentation,options:PresenterOptions)->Result<Self,PresenterError>{
        if presentation.slides.is_empty()||presentation.active_slide>=presentation.slides.len(){return Err(PresenterError::InvalidSlide);}
        let order=(0..presentation.slides.len()).collect::<Vec<_>>();
        let mut timings=Vec::with_capacity(order.len());
        let mut notes=Vec::with_capacity(order.len());
        for slide in &presentation.slides{
            timings.push(SlideTiming::default());
            notes.push(SpeakerNotes::parse(&slide.notes)?);
        }
        Ok(Self{
            options,order,current_position:presentation.active_slide,
            clock:PlaybackClock::default(),timings,
            timelines:vec![SlideTimeline::default();presentation.slides.len()],
            notes,started:false,
        })
    }
    pub fn current_slide_index(&self)->Option<usize>{self.order.get(self.current_position).copied()}
    pub fn current_timing(&self)->Option<SlideTiming>{self.current_slide_index().and_then(|index|self.timings.get(index).copied())}
    pub fn start(&mut self){
        self.started=true;
        let timing=self.current_timing().unwrap_or_default();
        self.clock.start(self.options.loop_playback);
        if self.options.advance_mode==AdvanceMode::Timed&&timing.duration_ms==0{
            self.clock.advance(0,0);
        }
    }
    pub fn pause(&mut self){self.clock.pause();}
    pub fn resume(&mut self){self.clock.resume();}
    pub fn stop(&mut self){self.clock.stop();self.started=false;}
    pub fn next(&mut self)->bool{
        if self.current_position+1<self.order.len(){self.current_position+=1;self.clock.start(self.options.loop_playback);true}
        else if self.options.loop_playback&&!self.order.is_empty(){self.current_position=0;self.clock.start(true);true}
        else{false}
    }
    pub fn previous(&mut self)->bool{
        if self.current_position>0{self.current_position-=1;self.clock.start(self.options.loop_playback);true}
        else if self.options.loop_playback&&!self.order.is_empty(){self.current_position=self.order.len()-1;self.clock.start(true);true}
        else{false}
    }
    pub fn jump_to(&mut self,slide_index:usize)->Result<(),PresenterError>{
        let position=self.order.iter().position(|index|*index==slide_index).ok_or(PresenterError::InvalidSlide)?;
        self.current_position=position;self.clock.start(self.options.loop_playback);Ok(())
    }
    pub fn advance_time(&mut self,delta_ms:u64)->bool{
        if self.options.advance_mode!=AdvanceMode::Timed||self.clock.state()!=PlaybackState::Playing{return false;}
        let timing=self.current_timing().unwrap_or_default();
        let before=self.clock.state();
        self.clock.advance(delta_ms,timing.duration_ms);
        if self.clock.state()==PlaybackState::Finished{self.next()}else{before!=self.clock.state()}
    }
    pub fn set_timing(&mut self,slide_index:usize,timing:SlideTiming)->Result<(),PresenterError>{
        if timing.duration_ms>24*60*60*1000||timing.transition_ms>10_000{return Err(PresenterError::InvalidTiming);}
        let entry=self.timings.get_mut(slide_index).ok_or(PresenterError::InvalidSlide)?;
        *entry=timing;Ok(())
    }
    pub fn snapshot(&self,presentation:&Presentation)->Result<PresenterSnapshot,PresenterError>{
        let slide_index=self.current_slide_index().ok_or(PresenterError::InvalidSlide)?;
        let slide=presentation.slides.get(slide_index).ok_or(PresenterError::InvalidSlide)?;
        let timing=self.timings.get(slide_index).copied().unwrap_or_default();
        let elapsed=self.clock.elapsed_ms();
        let remaining=(timing.duration_ms>elapsed).then_some(timing.duration_ms-elapsed);
        let progress=if timing.duration_ms==0{100}else{((elapsed as f64/timing.duration_ms as f64)*100.0).clamp(0.0,100.0) as u8};
        let next_title=self.order.get(self.current_position+1).and_then(|index|presentation.slides.get(*index)).map(|next|next.title.clone());
        let notes=self.notes.get(slide_index).map(SpeakerNotes::plain_text).unwrap_or_default();
        Ok(PresenterSnapshot{
            slide_index,slide_count:self.order.len(),elapsed_ms:elapsed,
            remaining_ms:remaining,progress_percent:progress,notes,next_slide_title:next_title,state:self.clock.state(),
        })
    }
    pub fn next_cue(&self)->Option<&SpeakerCue>{
        let slide=self.current_slide_index()?;
        self.notes.get(slide)?.next_pending_cue(self.clock.elapsed_ms())
    }
    pub fn complete_cue(&mut self,id:u64)->Result<(),PresenterError>{
        let slide=self.current_slide_index().ok_or(PresenterError::InvalidSlide)?;
        self.notes.get_mut(slide).ok_or(PresenterError::InvalidSlide)?.mark_cue_completed(id)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::presentation::Presentation;
    #[test]fn parses_speaker_notes_and_bullets(){
        let notes=SpeakerNotes::parse("Intro\\n- First point\\n  - Detail\\n").unwrap();
        assert_eq!(notes.paragraphs.len(),3);
        assert!(notes.paragraphs[1].bullet);
        assert_eq!(notes.paragraphs[2].level,1);
    }
    #[test]fn parses_timed_cues(){
        let notes=SpeakerNotes::parse("[cue: 01:30] Advance to the demo\\n").unwrap();
        assert_eq!(notes.cues[0].at_ms,90_000);
        assert_eq!(notes.cues[0].message,"Advance to the demo");
    }
    #[test]fn ignores_invalid_cue_syntax(){
        let notes=SpeakerNotes::parse("[cue: 00:90] invalid\\n").unwrap();
        assert!(notes.cues.is_empty());
    }
    #[test]fn cue_completion_is_explicit(){
        let mut notes=SpeakerNotes::parse("[cue: 00:05] Show chart\\n").unwrap();
        notes.mark_cue_completed(1).unwrap();
        assert!(notes.next_pending_cue(0).is_none());
    }
    #[test]fn session_starts_on_the_active_slide(){
        let mut presentation=Presentation::default();
        presentation.add_slide().unwrap();
        presentation.active_slide=1;
        let session=PresenterSession::new(&presentation,PresenterOptions::default()).unwrap();
        assert_eq!(session.current_slide_index(),Some(1));
    }
    #[test]fn manual_navigation_moves_and_wraps_only_when_enabled(){
        let mut presentation=Presentation::default();
        presentation.add_slide().unwrap();
        let mut session=PresenterSession::new(&presentation,PresenterOptions::default()).unwrap();
        assert!(session.next());assert!(!session.next());assert!(session.previous());
        session.options.loop_playback=true;assert!(session.previous());assert_eq!(session.current_slide_index(),Some(1));
    }
    #[test]fn jump_to_slide_validates_the_index(){
        let presentation=Presentation::default();
        let mut session=PresenterSession::new(&presentation,PresenterOptions::default()).unwrap();
        assert_eq!(session.jump_to(5),Err(PresenterError::InvalidSlide));
    }
    #[test]fn timed_playback_advances_after_slide_duration(){
        let mut presentation=Presentation::default();
        presentation.add_slide().unwrap();
        let mut session=PresenterSession::new(&presentation,PresenterOptions{advance_mode:AdvanceMode::Timed,..PresenterOptions::default()}).unwrap();
        session.set_timing(0,SlideTiming{duration_ms:100,transition_ms:20}).unwrap();
        session.start();assert!(session.advance_time(100));assert_eq!(session.current_slide_index(),Some(1));
    }
    #[test]fn snapshot_reports_notes_next_slide_and_progress(){
        let mut presentation=Presentation::default();
        presentation.slides[0].notes="Remember the introduction".into();
        presentation.add_slide().unwrap();
        let mut session=PresenterSession::new(&presentation,PresenterOptions::default()).unwrap();
        session.start();
        let snapshot=session.snapshot(&presentation).unwrap();
        assert!(snapshot.notes.contains("introduction"));
        assert_eq!(snapshot.next_slide_title,Some("Slide 2".into()));
    }
    #[test]fn timing_limits_are_enforced(){
        let presentation=Presentation::default();
        let mut session=PresenterSession::new(&presentation,PresenterOptions::default()).unwrap();
        assert_eq!(session.set_timing(0,SlideTiming{duration_ms:u64::MAX,transition_ms:0}),Err(PresenterError::InvalidTiming));
    }
}
