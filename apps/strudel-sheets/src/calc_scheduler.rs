//! Cooperative calculation scheduler for future incremental formula execution.
//! The scheduler stores cell identifiers and priorities, never formula values.
use std::cmp::Ordering;
use std::collections::{BinaryHeap,BTreeMap,BTreeSet,VecDeque};
pub const MAX_PENDING:usize=1_000_000;pub const MAX_BATCH:usize=10_000;pub const MAX_PRIORITY:u8=7;
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Hash)]pub struct CalcNode(pub u64);
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum CalcPriority{Visible,Edited,Dependency,Background,Prefetch}
impl CalcPriority{fn weight(self)->u8{match self{Self::Visible=>7,Self::Edited=>6,Self::Dependency=>5,Self::Background=>2,Self::Prefetch=>1}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]struct QueueEntry{priority:u8,sequence:u64,node:CalcNode}
impl Ord for QueueEntry{fn cmp(&self,other:&Self)->Ordering{self.priority.cmp(&other.priority).then_with(||other.sequence.cmp(&self.sequence))}}
impl PartialOrd for QueueEntry{fn partial_cmp(&self,other:&Self)->Option<Ordering>{Some(self.cmp(other))}}
#[derive(Clone,Debug,PartialEq,Eq)]pub enum SchedulerError{ResourceLimit,SequenceExhausted,InvalidBudget}
#[derive(Clone,Debug,Default)]pub struct CalculationScheduler{queue:BinaryHeap<QueueEntry>,queued:BTreeSet<CalcNode>,priorities:BTreeMap<CalcNode,u8>,sequence:u64,completed:u64,coalesced:u64}
impl CalculationScheduler{
 pub fn len(&self)->usize{self.queued.len()}pub fn is_empty(&self)->bool{self.queued.is_empty()}pub fn completed(&self)->u64{self.completed}pub fn coalesced(&self)->u64{self.coalesced}
 pub fn schedule(&mut self,node:CalcNode,priority:CalcPriority)->Result<bool,SchedulerError>{
  let weight=priority.weight();if let Some(current)=self.priorities.get(&node).copied(){self.coalesced=self.coalesced.saturating_add(1);if weight<=current{return Ok(false)}}
  if !self.queued.contains(&node)&&self.queued.len()>=MAX_PENDING{return Err(SchedulerError::ResourceLimit)}
  self.sequence=self.sequence.checked_add(1).ok_or(SchedulerError::SequenceExhausted)?;
  self.queued.insert(node);self.priorities.insert(node,weight);self.queue.push(QueueEntry{priority:weight,sequence:self.sequence,node});Ok(true)
 }
 pub fn cancel(&mut self,node:CalcNode)->bool{self.priorities.remove(&node).is_some()&&self.queued.remove(&node)}
 pub fn pop_batch(&mut self,budget:usize)->Result<Vec<CalcNode>,SchedulerError>{
  if budget==0||budget>MAX_BATCH{return Err(SchedulerError::InvalidBudget)}
  let mut result=Vec::with_capacity(budget.min(self.len()));
  while result.len()<budget{let Some(entry)=self.queue.pop()else{break};if self.priorities.get(&entry.node).copied()!=Some(entry.priority){continue}self.priorities.remove(&entry.node);self.queued.remove(&entry.node);result.push(entry.node);}
  self.completed=self.completed.saturating_add(result.len() as u64);Ok(result)
 }
 pub fn clear(&mut self){self.queue.clear();self.queued.clear();self.priorities.clear();}
 pub fn contains(&self,node:CalcNode)->bool{self.queued.contains(&node)}
 pub fn priority(&self,node:CalcNode)->Option<u8>{self.priorities.get(&node).copied()}
 pub fn compact(&mut self){if self.queue.len()>self.queued.len().saturating_mul(2).saturating_add(64){let entries:Vec<_>=self.priorities.iter().map(|(node,priority)|QueueEntry{priority:*priority,sequence:0,node:*node}).collect();self.queue=BinaryHeap::from(entries);}}
}
#[derive(Clone,Debug)]pub struct DirtyRegion{pub sheet:u32,pub min_row:u32,pub max_row:u32,pub min_column:u32,pub max_column:u32}
impl DirtyRegion{pub fn area(&self)->u64{(self.max_row.saturating_sub(self.min_row) as u64+1)*(self.max_column.saturating_sub(self.min_column) as u64+1)}pub fn contains(&self,row:u32,column:u32)->bool{self.min_row<=row&&row<=self.max_row&&self.min_column<=column&&column<=self.max_column}pub fn intersects(&self,other:&Self)->bool{self.sheet==other.sheet&&self.min_row<=other.max_row&&other.min_row<=self.max_row&&self.min_column<=other.max_column&&other.min_column<=self.max_column}pub fn merge(&mut self,other:&Self)->bool{if !self.intersects(other){return false}self.min_row=self.min_row.min(other.min_row);self.max_row=self.max_row.max(other.max_row);self.min_column=self.min_column.min(other.min_column);self.max_column=self.max_column.max(other.max_column);true}}
#[derive(Clone,Debug,Default)]pub struct DirtyRegionSet{regions:Vec<DirtyRegion>}
impl DirtyRegionSet{pub fn insert(&mut self,mut region:DirtyRegion){let mut index=0;while index<self.regions.len(){if region.merge(&self.regions[index]){self.regions.swap_remove(index);index=0}else{index+=1}}self.regions.push(region)}pub fn iter(&self)->impl Iterator<Item=&DirtyRegion>{self.regions.iter()}pub fn len(&self)->usize{self.regions.len()}pub fn clear(&mut self){self.regions.clear()}pub fn total_area(&self)->u64{self.regions.iter().map(DirtyRegion::area).sum()}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct CalculationBudget{pub max_cells:usize,pub max_micros:u64,pub max_depth:usize}
impl CalculationBudget{pub fn validate(self)->Result<(),SchedulerError>{if self.max_cells==0||self.max_cells>MAX_BATCH||self.max_micros==0||self.max_depth==0{return Err(SchedulerError::InvalidBudget)}Ok(())}pub fn should_yield(self,processed:usize,elapsed_micros:u64,depth:usize)->bool{processed>=self.max_cells||elapsed_micros>=self.max_micros||depth>=self.max_depth}}
#[cfg(test)]mod tests{use super::*;#[test]fn higher_priority_replaces_lower_priority(){let mut s=CalculationScheduler::default();s.schedule(CalcNode(1),CalcPriority::Background).unwrap();s.schedule(CalcNode(1),CalcPriority::Visible).unwrap();assert_eq!(s.pop_batch(1).unwrap(),vec![CalcNode(1)]);}
#[test]fn stale_queue_entries_are_skipped(){let mut s=CalculationScheduler::default();s.schedule(CalcNode(1),CalcPriority::Background).unwrap();s.schedule(CalcNode(1),CalcPriority::Visible).unwrap();assert_eq!(s.pop_batch(1).unwrap().len(),1);assert!(s.is_empty());}
#[test]fn cancel_removes_pending_node(){let mut s=CalculationScheduler::default();s.schedule(CalcNode(9),CalcPriority::Edited).unwrap();assert!(s.cancel(CalcNode(9)));assert_eq!(s.pop_batch(2).unwrap(),Vec::<CalcNode>::new());}
#[test]fn batch_budget_is_enforced(){let mut s=CalculationScheduler::default();assert_eq!(s.pop_batch(0),Err(SchedulerError::InvalidBudget));}
#[test]fn dirty_regions_merge_only_when_intersecting(){let mut set=DirtyRegionSet::default();set.insert(DirtyRegion{sheet:0,min_row:0,max_row:2,min_column:0,max_column:2});set.insert(DirtyRegion{sheet:0,min_row:2,max_row:4,min_column:1,max_column:3});set.insert(DirtyRegion{sheet:1,min_row:0,max_row:1,min_column:0,max_column:1});assert_eq!(set.len(),2);}
#[test]fn budget_yields_after_cell_limit(){let budget=CalculationBudget{max_cells:100,max_micros:500,max_depth:10};assert!(budget.should_yield(100,10,1));assert!(!budget.should_yield(1,10,1));}
}
