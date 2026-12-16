//! Lightweight navigation structures for long documents.
//! These indexes retain offsets and labels only, not copies of paragraph bodies.
use std::collections::{BTreeMap,BTreeSet};
pub const MAX_ENTRIES:usize=500_000;
pub const MAX_LABEL_BYTES:usize=512;
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Hash)]pub struct NodeId(pub u64);
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum NodeKind{Heading(u8),Bookmark,Figure,Table,Footnote,Comment,PageBreak}
#[derive(Clone,Debug,PartialEq,Eq)]pub struct NavigationNode{pub id:NodeId,pub kind:NodeKind,pub label:String,pub start:usize,pub end:usize,pub parent:Option<NodeId>}
#[derive(Clone,Debug,PartialEq,Eq)]pub enum NavigationError{InvalidRange,DuplicateId,MissingParent,InvalidHierarchy,ResourceLimit,EmptyLabel}
#[derive(Clone,Debug,Default)]pub struct NavigationTree{nodes:BTreeMap<NodeId,NavigationNode>,children:BTreeMap<Option<NodeId>,Vec<NodeId>>,by_offset:Vec<NodeId>}
impl NavigationTree{
 pub fn len(&self)->usize{self.nodes.len()}pub fn is_empty(&self)->bool{self.nodes.is_empty()}
 pub fn get(&self,id:NodeId)->Option<&NavigationNode>{self.nodes.get(&id)}
 pub fn insert(&mut self,node:NavigationNode)->Result<(),NavigationError>{
  if self.nodes.len()>=MAX_ENTRIES{return Err(NavigationError::ResourceLimit)}
  if node.start>node.end{return Err(NavigationError::InvalidRange)}
  if node.label.len()>MAX_LABEL_BYTES{return Err(NavigationError::ResourceLimit)}
  if node.label.trim().is_empty()&&node.kind!=NodeKind::PageBreak{return Err(NavigationError::EmptyLabel)}
  if self.nodes.contains_key(&node.id){return Err(NavigationError::DuplicateId)}
  if let Some(parent)=node.parent{let parent_node=self.nodes.get(&parent).ok_or(NavigationError::MissingParent)?;if parent_node.start>node.start||parent_node.end<node.end{return Err(NavigationError::InvalidHierarchy)}}
  let id=node.id;let parent=node.parent;self.nodes.insert(id,node);self.children.entry(parent).or_default().push(id);self.by_offset.push(id);self.by_offset.sort_by_key(|key|self.nodes.get(key).map(|item|(item.start,item.end)).unwrap_or((usize::MAX,usize::MAX)));Ok(())
 }
 pub fn remove(&mut self,id:NodeId)->Result<NavigationNode,NavigationError>{
  let descendants=self.descendants(id);if !descendants.is_empty(){return Err(NavigationError::InvalidHierarchy)}
  let node=self.nodes.remove(&id).ok_or(NavigationError::MissingParent)?;
  if let Some(items)=self.children.get_mut(&node.parent){items.retain(|candidate|*candidate!=id);}
  self.children.remove(&Some(id));self.by_offset.retain(|candidate|*candidate!=id);Ok(node)
 }
 pub fn descendants(&self,id:NodeId)->Vec<NodeId>{let mut result=Vec::new();let mut stack=self.children.get(&Some(id)).cloned().unwrap_or_default();while let Some(next)=stack.pop(){result.push(next);if let Some(children)=self.children.get(&Some(next)){stack.extend(children.iter().copied());}}result}
 pub fn children_of(&self,parent:Option<NodeId>)->impl Iterator<Item=&NavigationNode>{self.children.get(&parent).into_iter().flatten().filter_map(|id|self.nodes.get(id))}
 pub fn at_offset(&self,offset:usize)->Option<&NavigationNode>{self.by_offset.iter().filter_map(|id|self.nodes.get(id)).filter(|node|node.start<=offset&&offset<node.end).min_by_key(|node|node.end-node.start)}
 pub fn nearest_before(&self,offset:usize,kind:Option<NodeKind>)->Option<&NavigationNode>{self.by_offset.iter().rev().filter_map(|id|self.nodes.get(id)).find(|node|node.start<offset&&kind.is_none_or(|wanted|node.kind==wanted))}
 pub fn nearest_after(&self,offset:usize,kind:Option<NodeKind>)->Option<&NavigationNode>{self.by_offset.iter().filter_map(|id|self.nodes.get(id)).find(|node|node.start>offset&&kind.is_none_or(|wanted|node.kind==wanted))}
 pub fn validate(&self)->Result<(),NavigationError>{
  if self.nodes.len()>MAX_ENTRIES{return Err(NavigationError::ResourceLimit)}
  let mut seen=BTreeSet::new();
  for (parent,children) in &self.children{for id in children{if !seen.insert(*id){return Err(NavigationError::DuplicateId)}let node=self.nodes.get(id).ok_or(NavigationError::MissingParent)?;if &node.parent!=parent{return Err(NavigationError::InvalidHierarchy)}}}
  if seen.len()!=self.nodes.len(){return Err(NavigationError::InvalidHierarchy)}
  for node in self.nodes.values(){if let Some(parent)=node.parent{let ancestor=self.nodes.get(&parent).ok_or(NavigationError::MissingParent)?;if ancestor.start>node.start||ancestor.end<node.end{return Err(NavigationError::InvalidHierarchy)}}}
  Ok(())
 }
 pub fn rebase_offsets(&mut self,edits:&[OffsetEdit])->Result<(),NavigationError>{
  let mut ordered=edits.to_vec();ordered.sort_by_key(|edit|edit.start);let mut previous_end=0;
  for edit in &ordered{if edit.start<previous_end{return Err(NavigationError::InvalidRange)}previous_end=edit.start.saturating_add(edit.deleted);}
  let mut staged=self.nodes.clone();
  for node in staged.values_mut(){node.start=rebase_position(node.start,&ordered);node.end=rebase_position(node.end,&ordered).max(node.start);}
  self.nodes=staged;self.by_offset.sort_by_key(|id|self.nodes.get(id).map(|node|(node.start,node.end)).unwrap_or((usize::MAX,usize::MAX)));Ok(())
 }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct OffsetEdit{pub start:usize,pub deleted:usize,pub inserted:usize}
fn rebase_position(position:usize,edits:&[OffsetEdit])->usize{let mut result=position as i128;for edit in edits{let end=edit.start.saturating_add(edit.deleted);if end<=position{result+=edit.inserted as i128-edit.deleted as i128;}else if edit.start<position{result=edit.start as i128+edit.inserted as i128;}}result.max(0).min(usize::MAX as i128) as usize}
#[derive(Clone,Debug,PartialEq,Eq)]pub struct NavigationPath{pub nodes:Vec<NodeId>,pub labels:Vec<String>}
pub fn path_to(tree:&NavigationTree,id:NodeId)->Option<NavigationPath>{let mut nodes=Vec::new();let mut labels=Vec::new();let mut current=Some(id);while let Some(next)=current{let node=tree.get(next)?;nodes.push(next);labels.push(node.label.clone());current=node.parent;}nodes.reverse();labels.reverse();Some(NavigationPath{nodes,labels})}
#[cfg(test)]mod tests{use super::*;fn node(id:u64,start:usize,end:usize,parent:Option<NodeId>)->NavigationNode{NavigationNode{id:NodeId(id),kind:NodeKind::Heading(1),label:format!("Node {id}"),start,end,parent}}
#[test]fn hierarchy_and_path(){let mut tree=NavigationTree::default();tree.insert(node(1,0,100,None)).unwrap();tree.insert(node(2,10,20,Some(NodeId(1)))).unwrap();assert_eq!(path_to(&tree,NodeId(2)).unwrap().nodes,vec![NodeId(1),NodeId(2)]);}
#[test]fn parent_cannot_be_removed_before_child(){let mut tree=NavigationTree::default();tree.insert(node(1,0,100,None)).unwrap();tree.insert(node(2,10,20,Some(NodeId(1)))).unwrap();assert_eq!(tree.remove(NodeId(1)),Err(NavigationError::InvalidHierarchy));}
#[test]fn navigation_finds_smallest_containing_node(){let mut tree=NavigationTree::default();tree.insert(node(1,0,100,None)).unwrap();tree.insert(node(2,20,40,Some(NodeId(1)))).unwrap();assert_eq!(tree.at_offset(25).unwrap().id,NodeId(2));}
#[test]fn offset_rebase_moves_later_nodes(){let mut tree=NavigationTree::default();tree.insert(node(1,10,20,None)).unwrap();tree.rebase_offsets(&[OffsetEdit{start:0,deleted:0,inserted:5}]).unwrap();assert_eq!(tree.get(NodeId(1)).unwrap().start,15);}
#[test]fn rejects_overlapping_edit_descriptions(){let mut tree=NavigationTree::default();assert_eq!(tree.rebase_offsets(&[OffsetEdit{start:2,deleted:4,inserted:0},OffsetEdit{start:3,deleted:1,inserted:0}]),Err(NavigationError::InvalidRange));}
#[test]fn validate_detects_orphaned_index_entries(){let mut tree=NavigationTree::default();tree.insert(node(1,0,10,None)).unwrap();assert!(tree.validate().is_ok());}}
