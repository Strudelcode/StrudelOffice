//! Bounded cooperative task queue for foreground-aware background work.
use std::collections::VecDeque;
pub const MAX_PENDING_TASKS:usize=1_024;
pub const MAX_ACTIVE_TASKS:usize=8;
pub const MAX_RESERVED_MEMORY_BYTES:u64=1024*1024*1024;
#[derive(Debug,Clone,Copy,PartialEq,Eq,Hash)]pub enum TaskKind{FormulaRecalculation,DocumentLayout,SearchIndex,Thumbnail,Autosave,Spellcheck,Import,Export,CacheMaintenance}
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]pub enum TaskPriority{Background,Normal,Interactive,Critical}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum TaskState{Pending,Running,Completed,Failed,Cancelled}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct TaskDefinition{pub kind:TaskKind,pub priority:TaskPriority,pub owner:String,pub coalesce_key:Option<String>,pub estimated_memory_bytes:u64,pub foreground_only:bool,pub cancellable:bool,pub generation:u64}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct TaskLease{pub id:u64,pub worker_id:u64,pub generation:u64,pub memory_bytes:u64}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct TaskRecord{pub id:u64,pub definition:TaskDefinition,pub state:TaskState,pub created_at_ms:u64,pub started_at_ms:Option<u64>,pub finished_at_ms:Option<u64>,pub attempts:u8,pub error:Option<String>,pub lease:Option<TaskLease>}
#[derive(Debug,Clone,Copy,PartialEq,Eq,Default)]pub struct TaskStats{pub pending:usize,pub running:usize,pub completed:usize,pub failed:usize,pub cancelled:usize,pub reserved_memory_bytes:u64}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum TaskQueueError{InvalidDefinition,QueueFull,TooManyWorkers,MemoryBudgetExceeded,MissingTask,InvalidLease,NotCancellable,GenerationOverflow}
impl std::fmt::Display for TaskQueueError{fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{f.write_str(match self{Self::InvalidDefinition=>"task definition is invalid",Self::QueueFull=>"task queue is full",Self::TooManyWorkers=>"too many tasks are running concurrently",Self::MemoryBudgetExceeded=>"task memory reservation exceeds the available budget",Self::MissingTask=>"task does not exist",Self::InvalidLease=>"task lease is invalid or stale",Self::NotCancellable=>"task cannot be cancelled",Self::GenerationOverflow=>"task ID counter overflowed"})}}
impl std::error::Error for TaskQueueError{}
#[derive(Debug,Clone,PartialEq,Eq)]pub struct TaskQueue{records:VecDeque<TaskRecord>,next_id:u64,running_memory:u64,memory_budget:u64,max_active:usize,foreground:bool,paused:bool}
impl Default for TaskQueue{fn default()->Self{Self::new(MAX_RESERVED_MEMORY_BYTES,MAX_ACTIVE_TASKS)}}
impl TaskQueue{
 pub fn new(memory_budget:u64,max_active:usize)->Self{Self{records:VecDeque::new(),next_id:0,running_memory:0,memory_budget:memory_budget.min(MAX_RESERVED_MEMORY_BYTES),max_active:max_active.clamp(1,MAX_ACTIVE_TASKS),foreground:true,paused:false}}
 pub fn set_foreground(&mut self,foreground:bool){self.foreground=foreground;}
 pub fn set_paused(&mut self,paused:bool){self.paused=paused;}
 pub fn enqueue(&mut self,definition:TaskDefinition,now_ms:u64)->Result<u64,TaskQueueError>{
  if definition.owner.trim().is_empty()||definition.owner.len()>128||definition.coalesce_key.as_ref().is_some_and(|key|key.len()>256)||definition.estimated_memory_bytes>self.memory_budget{return Err(TaskQueueError::InvalidDefinition);}
  if let Some(key)=&definition.coalesce_key{if let Some(existing)=self.records.iter_mut().find(|record|record.state==TaskState::Pending&&record.definition.owner==definition.owner&&record.definition.kind==definition.kind&&record.definition.coalesce_key.as_ref()==Some(key)){existing.definition=definition;existing.created_at_ms=now_ms;existing.error=None;return Ok(existing.id);}}
  if self.records.iter().filter(|record|record.state==TaskState::Pending).count()>=MAX_PENDING_TASKS{return Err(TaskQueueError::QueueFull);}
  self.next_id=self.next_id.checked_add(1).ok_or(TaskQueueError::GenerationOverflow)?;let id=self.next_id;
  self.records.push_back(TaskRecord{id,definition,state:TaskState::Pending,created_at_ms:now_ms,started_at_ms:None,finished_at_ms:None,attempts:0,error:None,lease:None});Ok(id)
 }
 pub fn claim_next(&mut self,worker_id:u64,now_ms:u64)->Result<Option<TaskLease>,TaskQueueError>{
  if self.paused{return Ok(None);}let running=self.records.iter().filter(|record|record.state==TaskState::Running).count();if running>=self.max_active{return Err(TaskQueueError::TooManyWorkers);}
  let available=self.memory_budget.saturating_sub(self.running_memory);
  let candidate=self.records.iter().enumerate().filter(|(_,record)|record.state==TaskState::Pending).filter(|(_,record)|!record.definition.foreground_only||self.foreground).filter(|(_,record)|record.definition.estimated_memory_bytes<=available).max_by(|(_,left),(_,right)|left.definition.priority.cmp(&right.definition.priority).then_with(||right.created_at_ms.cmp(&left.created_at_ms))).map(|(index,_)|index);
  let Some(index)=candidate else{return Ok(None);};let record=&mut self.records[index];record.attempts=record.attempts.saturating_add(1);
  let lease=TaskLease{id:record.id,worker_id,generation:record.definition.generation,memory_bytes:record.definition.estimated_memory_bytes};
  record.state=TaskState::Running;record.started_at_ms=Some(now_ms);record.lease=Some(lease);self.running_memory=self.running_memory.saturating_add(lease.memory_bytes);Ok(Some(lease))
 }
 fn release_lease(&mut self,lease:TaskLease)->Result<usize,TaskQueueError>{let index=self.records.iter().position(|record|record.id==lease.id).ok_or(TaskQueueError::MissingTask)?;let record=&self.records[index];if record.state!=TaskState::Running||record.lease!=Some(lease){return Err(TaskQueueError::InvalidLease);}self.running_memory=self.running_memory.saturating_sub(lease.memory_bytes);Ok(index)}
 pub fn complete(&mut self,lease:TaskLease,now_ms:u64)->Result<(),TaskQueueError>{let index=self.release_lease(lease)?;let record=&mut self.records[index];record.state=TaskState::Completed;record.finished_at_ms=Some(now_ms);record.lease=None;Ok(())}
 pub fn fail(&mut self,lease:TaskLease,error:impl Into<String>,now_ms:u64)->Result<(),TaskQueueError>{let index=self.release_lease(lease)?;let record=&mut self.records[index];record.state=TaskState::Failed;record.finished_at_ms=Some(now_ms);record.error=Some(error.into().chars().take(1024).collect());record.lease=None;Ok(())}
 pub fn cancel(&mut self,id:u64,now_ms:u64)->Result<(),TaskQueueError>{
  let index=self.records.iter().position(|record|record.id==id).ok_or(TaskQueueError::MissingTask)?;let record=&mut self.records[index];if !record.definition.cancellable{return Err(TaskQueueError::NotCancellable);}
  if matches!(record.state,TaskState::Completed|TaskState::Failed|TaskState::Cancelled){return Ok(());}
  if let Some(lease)=record.lease.take(){self.running_memory=self.running_memory.saturating_sub(lease.memory_bytes);}record.state=TaskState::Cancelled;record.finished_at_ms=Some(now_ms);Ok(())
 }
 pub fn cancel_owner(&mut self,owner:&str,now_ms:u64)->usize{let ids=self.records.iter().filter(|record|record.definition.owner==owner&&record.definition.cancellable&&matches!(record.state,TaskState::Pending|TaskState::Running)).map(|record|record.id).collect::<Vec<_>>();let mut count=0;for id in ids{if self.cancel(id,now_ms).is_ok(){count+=1;}}count}
 pub fn get(&self,id:u64)->Option<&TaskRecord>{self.records.iter().find(|record|record.id==id)}
 pub fn stats(&self)->TaskStats{let mut stats=TaskStats{reserved_memory_bytes:self.running_memory,..TaskStats::default()};for record in &self.records{match record.state{TaskState::Pending=>stats.pending+=1,TaskState::Running=>stats.running+=1,TaskState::Completed=>stats.completed+=1,TaskState::Failed=>stats.failed+=1,TaskState::Cancelled=>stats.cancelled+=1}}stats}
 pub fn prune_finished(&mut self,keep:usize)->usize{let mut removed=0;while self.records.iter().filter(|record|matches!(record.state,TaskState::Completed|TaskState::Failed|TaskState::Cancelled)).count()>keep{let Some(index)=self.records.iter().position(|record|matches!(record.state,TaskState::Completed|TaskState::Failed|TaskState::Cancelled))else{break;};self.records.remove(index);removed+=1;}removed}
 pub fn validate(&self)->Result<(),TaskQueueError>{if self.running_memory>self.memory_budget{return Err(TaskQueueError::MemoryBudgetExceeded);}let running=self.records.iter().filter(|record|record.state==TaskState::Running).count();if running>self.max_active{return Err(TaskQueueError::TooManyWorkers);}let memory=self.records.iter().filter(|record|record.state==TaskState::Running).filter_map(|record|record.lease).map(|lease|lease.memory_bytes).sum::<u64>();if memory!=self.running_memory{return Err(TaskQueueError::MemoryBudgetExceeded);}Ok(())}
}
#[cfg(test)]mod tests{
 use super::*;fn task(kind:TaskKind,priority:TaskPriority,memory:u64)->TaskDefinition{TaskDefinition{kind,priority,owner:"document-1".into(),coalesce_key:None,estimated_memory_bytes:memory,foreground_only:false,cancellable:true,generation:1}}
 #[test]fn claims_highest_priority_first(){let mut q=TaskQueue::default();q.enqueue(task(TaskKind::CacheMaintenance,TaskPriority::Background,10),0).unwrap();let id=q.enqueue(task(TaskKind::FormulaRecalculation,TaskPriority::Interactive,10),1).unwrap();assert_eq!(q.claim_next(1,2).unwrap().unwrap().id,id);}
 #[test]fn coalesces_pending_tasks(){let mut q=TaskQueue::default();let mut item=task(TaskKind::DocumentLayout,TaskPriority::Normal,10);item.coalesce_key=Some("page-1".into());let id=q.enqueue(item.clone(),0).unwrap();item.generation=2;assert_eq!(q.enqueue(item,10).unwrap(),id);assert_eq!(q.stats().pending,1);assert_eq!(q.get(id).unwrap().definition.generation,2);}
 #[test]fn reserves_and_releases_memory(){let mut q=TaskQueue::new(100,2);let id=q.enqueue(task(TaskKind::Import,TaskPriority::Normal,80),0).unwrap();let lease=q.claim_next(1,1).unwrap().unwrap();assert_eq!(q.stats().reserved_memory_bytes,80);q.complete(lease,2).unwrap();assert_eq!(q.stats().reserved_memory_bytes,0);assert_eq!(q.get(id).unwrap().state,TaskState::Completed);}
 #[test]fn background_tasks_wait_until_foreground(){let mut q=TaskQueue::default();let mut item=task(TaskKind::Thumbnail,TaskPriority::Background,10);item.foreground_only=true;q.enqueue(item,0).unwrap();q.set_foreground(false);assert!(q.claim_next(1,1).unwrap().is_none());q.set_foreground(true);assert!(q.claim_next(1,2).unwrap().is_some());}
 #[test]fn paused_queue_does_not_claim_work(){let mut q=TaskQueue::default();q.enqueue(task(TaskKind::Spellcheck,TaskPriority::Normal,10),0).unwrap();q.set_paused(true);assert!(q.claim_next(1,1).unwrap().is_none());}
 #[test]fn memory_budget_prevents_overcommit(){let mut q=TaskQueue::new(100,2);q.enqueue(task(TaskKind::Import,TaskPriority::Normal,80),0).unwrap();q.enqueue(task(TaskKind::Export,TaskPriority::Normal,80),0).unwrap();q.claim_next(1,1).unwrap();assert!(q.claim_next(2,2).unwrap().is_none());assert_eq!(q.validate(),Ok(()));}
 #[test]fn cancellation_releases_running_memory(){let mut q=TaskQueue::new(100,2);let id=q.enqueue(task(TaskKind::Export,TaskPriority::Normal,50),0).unwrap();q.claim_next(1,1).unwrap();q.cancel(id,2).unwrap();assert_eq!(q.stats().reserved_memory_bytes,0);assert_eq!(q.get(id).unwrap().state,TaskState::Cancelled);}
 #[test]fn non_cancellable_work_rejects_cancel(){let mut q=TaskQueue::default();let mut item=task(TaskKind::Autosave,TaskPriority::Critical,10);item.cancellable=false;let id=q.enqueue(item,0).unwrap();assert_eq!(q.cancel(id,1),Err(TaskQueueError::NotCancellable));}
 #[test]fn owner_cancellation_stops_all_owned_work(){let mut q=TaskQueue::default();let a=q.enqueue(task(TaskKind::Spellcheck,TaskPriority::Normal,10),0).unwrap();let b=q.enqueue(task(TaskKind::Thumbnail,TaskPriority::Background,10),0).unwrap();assert_eq!(q.cancel_owner("document-1",1),2);assert_eq!(q.get(a).unwrap().state,TaskState::Cancelled);assert_eq!(q.get(b).unwrap().state,TaskState::Cancelled);}
 #[test]fn stale_leases_cannot_complete_work(){let mut q=TaskQueue::default();q.enqueue(task(TaskKind::Import,TaskPriority::Normal,10),0).unwrap();let lease=q.claim_next(1,1).unwrap().unwrap();let wrong=TaskLease{worker_id:2,..lease};assert_eq!(q.complete(wrong,2),Err(TaskQueueError::InvalidLease));}
 #[test]fn prunes_completed_history(){let mut q=TaskQueue::default();for now in 0..5{q.enqueue(task(TaskKind::CacheMaintenance,TaskPriority::Background,0),now).unwrap();let lease=q.claim_next(1,now).unwrap().unwrap();q.complete(lease,now+1).unwrap();}assert_eq!(q.prune_finished(2),3);assert_eq!(q.records.len(),2);}
}