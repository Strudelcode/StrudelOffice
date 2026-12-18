//! Time-driven autosave state machine with debounce, backoff and foreground gating.
pub const MIN_DEBOUNCE_MS:u64=100;
pub const MAX_DEBOUNCE_MS:u64=60_000;
pub const MAX_RETRY_BACKOFF_MS:u64=10*60*1000;
pub const MAX_MINIMUM_INTERVAL_MS:u64=60*60*1000;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct AutosavePolicy{
    pub enabled:bool,
    pub debounce_ms:u64,
    pub max_delay_ms:u64,
    pub minimum_interval_ms:u64,
    pub retry_backoff_ms:u64,
    pub maximum_retries:u8,
}
impl Default for AutosavePolicy{
    fn default()->Self{Self{enabled:true,debounce_ms:1500,max_delay_ms:15_000,minimum_interval_ms:5_000,retry_backoff_ms:10_000,maximum_retries:5}}
}
impl AutosavePolicy{
    pub fn validate(self)->Result<Self,AutosaveError>{
        if self.debounce_ms<MIN_DEBOUNCE_MS||self.debounce_ms>MAX_DEBOUNCE_MS
            ||self.max_delay_ms<self.debounce_ms||self.max_delay_ms>10*60*1000
            ||self.minimum_interval_ms>MAX_MINIMUM_INTERVAL_MS||self.retry_backoff_ms>MAX_RETRY_BACKOFF_MS
            ||self.maximum_retries>20{return Err(AutosaveError::InvalidPolicy);}
        Ok(self)
    }
}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum AutosaveState{Clean,Dirty,Waiting,Ready,Saving,Backoff,Paused,Disabled}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum DirtyReason{UserEdit,Import,FormatChange,MetadataChange,ExternalChange}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct SaveTicket{pub generation:u64,pub started_at_ms:u64,pub retry:u8}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum AutosaveError{InvalidPolicy,GenerationOverflow,StaleTicket,NotSaving}
impl std::fmt::Display for AutosaveError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidPolicy=>"autosave policy is invalid",Self::GenerationOverflow=>"autosave generation counter overflowed",Self::StaleTicket=>"autosave completion belongs to an obsolete document generation",Self::NotSaving=>"autosave is not currently running"})}}
impl std::error::Error for AutosaveError{}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct AutosaveScheduler{
    pub policy:AutosavePolicy,
    pub state:AutosaveState,
    generation:u64,
    dirty_since_ms:Option<u64>,
    last_edit_ms:Option<u64>,
    last_save_ms:Option<u64>,
    retry_at_ms:Option<u64>,
    retries:u8,
    ticket:Option<SaveTicket>,
    paused:bool,
}
impl Default for AutosaveScheduler{
    fn default()->Self{Self::new(AutosavePolicy::default()).expect("default autosave policy is valid")}
}
impl AutosaveScheduler{
    pub fn new(policy:AutosavePolicy)->Result<Self,AutosaveError>{
        let policy=policy.validate()?;
        Ok(Self{policy,state:if policy.enabled{AutosaveState::Clean}else{AutosaveState::Disabled},
            generation:0,dirty_since_ms:None,last_edit_ms:None,last_save_ms:None,retry_at_ms:None,
            retries:0,ticket:None,paused:false})
    }
    pub fn generation(&self)->u64{self.generation}
    pub fn mark_dirty(&mut self,now_ms:u64,_reason:DirtyReason)->Result<(),AutosaveError>{
        self.generation=self.generation.checked_add(1).ok_or(AutosaveError::GenerationOverflow)?;
        self.dirty_since_ms.get_or_insert(now_ms);
        self.last_edit_ms=Some(now_ms);
        self.retries=0;
        self.retry_at_ms=None;
        if !self.policy.enabled{self.state=AutosaveState::Disabled;}
        else if self.paused{self.state=AutosaveState::Paused;}
        else if self.ticket.is_some(){self.state=AutosaveState::Saving;}
        else{self.state=AutosaveState::Waiting;}
        Ok(())
    }
    pub fn set_enabled(&mut self,enabled:bool){
        self.policy.enabled=enabled;
        self.state=if !enabled{AutosaveState::Disabled}else if self.dirty_since_ms.is_some(){
            if self.paused{AutosaveState::Paused}else{AutosaveState::Waiting}
        }else{AutosaveState::Clean};
    }
    pub fn set_paused(&mut self,paused:bool){
        self.paused=paused;
        if paused&&self.ticket.is_none()&&self.dirty_since_ms.is_some(){self.state=AutosaveState::Paused;}
        else if !paused&&self.dirty_since_ms.is_some()&&self.ticket.is_none(){self.state=AutosaveState::Waiting;}
        else if !paused&&self.dirty_since_ms.is_none(){self.state=AutosaveState::Clean;}
    }
    pub fn due_at_ms(&self)->Option<u64>{
        if !self.policy.enabled||self.paused||self.ticket.is_some(){return None;}
        let dirty=self.dirty_since_ms?;let last_edit=self.last_edit_ms?;
        let debounce=last_edit.saturating_add(self.policy.debounce_ms);
        let maximum=dirty.saturating_add(self.policy.max_delay_ms);
        let mut due=debounce.min(maximum);
        if let Some(last_save)=self.last_save_ms{due=due.max(last_save.saturating_add(self.policy.minimum_interval_ms));}
        if let Some(retry)=self.retry_at_ms{due=due.max(retry);}
        Some(due)
    }
    pub fn begin_if_due(&mut self,now_ms:u64)->Option<SaveTicket>{
        let due=self.due_at_ms()?;
        if now_ms<due{return None;}
        let ticket=SaveTicket{generation:self.generation,started_at_ms:now_ms,retry:self.retries};
        self.ticket=Some(ticket);self.state=AutosaveState::Saving;Some(ticket)
    }
    pub fn complete(&mut self,ticket:SaveTicket,success:bool,now_ms:u64)->Result<(),AutosaveError>{
        let current=self.ticket.ok_or(AutosaveError::NotSaving)?;
        if current!=ticket{return Err(AutosaveError::StaleTicket);}
        self.ticket=None;
        if success{
            self.last_save_ms=Some(now_ms);
            if ticket.generation==self.generation{
                self.dirty_since_ms=None;self.last_edit_ms=None;self.retry_at_ms=None;self.retries=0;
                self.state=AutosaveState::Clean;
            }else{
                self.dirty_since_ms.get_or_insert(now_ms);
                self.state=if self.paused{AutosaveState::Paused}else{AutosaveState::Waiting};
            }
        }else{
            self.retries=self.retries.saturating_add(1);
            if self.retries>self.policy.maximum_retries{
                self.retry_at_ms=None;
                self.state=AutosaveState::Dirty;
            }else{
                let multiplier=1u64.checked_shl((self.retries-1).min(16) as u32).unwrap_or(u64::MAX);
                let delay=self.policy.retry_backoff_ms.saturating_mul(multiplier).min(MAX_RETRY_BACKOFF_MS);
                self.retry_at_ms=Some(now_ms.saturating_add(delay));
                self.state=AutosaveState::Backoff;
            }
        }
        Ok(())
    }
    pub fn cancel(&mut self){
        self.ticket=None;
        self.state=if !self.policy.enabled{AutosaveState::Disabled}
            else if self.dirty_since_ms.is_some(){AutosaveState::Dirty}else{AutosaveState::Clean};
    }
    pub fn mark_clean(&mut self){
        self.ticket=None;self.dirty_since_ms=None;self.last_edit_ms=None;self.retry_at_ms=None;
        self.retries=0;self.state=if self.policy.enabled{AutosaveState::Clean}else{AutosaveState::Disabled};
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn debounces_edits_and_saves_after_idle(){
        let mut scheduler=AutosaveScheduler::default();scheduler.mark_dirty(100,DirtyReason::UserEdit).unwrap();
        assert!(scheduler.begin_if_due(1599).is_none());
        let ticket=scheduler.begin_if_due(1600).unwrap();
        scheduler.complete(ticket,true,1700).unwrap();assert_eq!(scheduler.state,AutosaveState::Clean);
    }
    #[test]fn maximum_delay_prevents_continuous_typing_starvation(){
        let policy=AutosavePolicy{debounce_ms:1000,max_delay_ms:3000,..AutosavePolicy::default()};
        let mut scheduler=AutosaveScheduler::new(policy).unwrap();scheduler.mark_dirty(0,DirtyReason::UserEdit).unwrap();
        scheduler.mark_dirty(1000,DirtyReason::UserEdit).unwrap();scheduler.mark_dirty(2000,DirtyReason::UserEdit).unwrap();
        assert_eq!(scheduler.due_at_ms(),Some(3000));
    }
    #[test]fn minimum_interval_prevents_back_to_back_saves(){
        let mut scheduler=AutosaveScheduler::default();scheduler.mark_dirty(0,DirtyReason::UserEdit).unwrap();
        let ticket=scheduler.begin_if_due(1500).unwrap();scheduler.complete(ticket,true,1600).unwrap();
        scheduler.mark_dirty(1700,DirtyReason::UserEdit).unwrap();
        assert_eq!(scheduler.due_at_ms(),Some(6600));
    }
    #[test]fn pause_suspends_due_work_without_losing_dirty_state(){
        let mut scheduler=AutosaveScheduler::default();scheduler.mark_dirty(0,DirtyReason::UserEdit).unwrap();
        scheduler.set_paused(true);assert_eq!(scheduler.state,AutosaveState::Paused);assert!(scheduler.begin_if_due(5000).is_none());
        scheduler.set_paused(false);assert!(scheduler.begin_if_due(5000).is_some());
    }
    #[test]fn failure_uses_exponential_backoff(){
        let mut scheduler=AutosaveScheduler::default();scheduler.mark_dirty(0,DirtyReason::UserEdit).unwrap();
        let ticket=scheduler.begin_if_due(1500).unwrap();scheduler.complete(ticket,false,1500).unwrap();
        assert_eq!(scheduler.state,AutosaveState::Backoff);assert_eq!(scheduler.due_at_ms(),Some(11_500));
    }
    #[test]fn edits_during_save_keep_new_generation_dirty(){
        let mut scheduler=AutosaveScheduler::default();scheduler.mark_dirty(0,DirtyReason::UserEdit).unwrap();
        let ticket=scheduler.begin_if_due(1500).unwrap();scheduler.mark_dirty(1600,DirtyReason::UserEdit).unwrap();
        scheduler.complete(ticket,true,1700).unwrap();assert_eq!(scheduler.state,AutosaveState::Waiting);
    }
    #[test]fn stale_and_missing_save_tickets_are_rejected(){
        let mut scheduler=AutosaveScheduler::default();scheduler.mark_dirty(0,DirtyReason::UserEdit).unwrap();
        let ticket=scheduler.begin_if_due(1500).unwrap();let wrong=SaveTicket{generation:ticket.generation+1,..ticket};
        assert_eq!(scheduler.complete(wrong,true,1600),Err(AutosaveError::StaleTicket));
    }
    #[test]fn disabled_autosave_retains_dirty_state(){
        let mut scheduler=AutosaveScheduler::default();scheduler.set_enabled(false);
        scheduler.mark_dirty(0,DirtyReason::UserEdit).unwrap();assert_eq!(scheduler.state,AutosaveState::Disabled);
        assert!(scheduler.begin_if_due(100_000).is_none());
    }
    #[test]fn validates_policy_bounds(){
        assert_eq!(AutosaveScheduler::new(AutosavePolicy{debounce_ms:1,..AutosavePolicy::default()}).err(),Some(AutosaveError::InvalidPolicy));
    }
    #[test]
    fn supports_long_user_save_intervals_without_delaying_the_first_checkpoint() {
        let policy = AutosavePolicy {
            debounce_ms: 1_500,
            max_delay_ms: 15_000,
            minimum_interval_ms: 60 * 60 * 1000,
            ..AutosavePolicy::default()
        };
        let mut scheduler = AutosaveScheduler::new(policy).unwrap();
        scheduler.mark_dirty(0, DirtyReason::UserEdit).unwrap();
        assert_eq!(scheduler.due_at_ms(), Some(1_500));
        let ticket = scheduler.begin_if_due(1_500).unwrap();
        scheduler.complete(ticket, true, 2_000).unwrap();
        scheduler.mark_dirty(3_000, DirtyReason::UserEdit).unwrap();
        assert_eq!(scheduler.due_at_ms(), Some(3_602_000));
    }

}
