//! Incremental formula dependency graph for StrudelSheets.
use std::collections::{BTreeMap,BTreeSet,VecDeque};
#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord,Hash)]pub struct CellRef{pub sheet:u32,pub row:u32,pub column:u32}
impl CellRef{pub const fn new(sheet:u32,row:u32,column:u32)->Self{Self{sheet,row,column}}}
#[derive(Debug,Clone,PartialEq,Eq)]pub enum GraphError{Cycle(Vec<CellRef>),TooManyDependents{limit:usize}}
#[derive(Debug,Clone,Default,PartialEq,Eq)]pub struct DependencyGraph{dependencies:BTreeMap<CellRef,BTreeSet<CellRef>>,dependents:BTreeMap<CellRef,BTreeSet<CellRef>>}
impl DependencyGraph{
 pub fn formula_count(&self)->usize{self.dependencies.len()}pub fn edge_count(&self)->usize{self.dependencies.values().map(BTreeSet::len).sum()}
 pub fn dependencies_of(&self,c:CellRef)->impl Iterator<Item=CellRef>+'_ {self.dependencies.get(&c).into_iter().flat_map(|s|s.iter().copied())}
 pub fn dependents_of(&self,c:CellRef)->impl Iterator<Item=CellRef>+'_ {self.dependents.get(&c).into_iter().flat_map(|s|s.iter().copied())}
 pub fn set_dependencies<I:IntoIterator<Item=CellRef>>(&mut self,formula:CellRef,precedents:I)->Result<(),GraphError>{
  let next:BTreeSet<_>=precedents.into_iter().collect();if next.contains(&formula){return Err(GraphError::Cycle(vec![formula,formula]));}
  let old=self.dependencies.insert(formula,next.clone());if let Some(prev)=&old{for d in prev{if let Some(children)=self.dependents.get_mut(d){children.remove(&formula);}}}
  self.dependents.retain(|_,s|!s.is_empty());for d in next{self.dependents.entry(d).or_default().insert(formula);}
  if let Err(e)=self.topological_order(){self.dependencies.remove(&formula);if let Some(prev)=old.clone(){self.dependencies.insert(formula,prev.clone());}
   for children in self.dependents.values_mut(){children.remove(&formula);}self.dependents.retain(|_,s|!s.is_empty());if let Some(prev)=old{for d in prev{self.dependents.entry(d).or_default().insert(formula);}}return Err(e);}
  Ok(())
 }
 pub fn remove_formula(&mut self,c:CellRef){if let Some(prev)=self.dependencies.remove(&c){for d in prev{if let Some(s)=self.dependents.get_mut(&d){s.remove(&c);}}}self.dependents.retain(|_,s|!s.is_empty());}
 pub fn topological_order(&self)->Result<Vec<CellRef>,GraphError>{
  let mut degree:BTreeMap<_,usize>=self.dependencies.keys().map(|c|(*c,0)).collect();
  for (formula,prev) in &self.dependencies{for d in prev{if degree.contains_key(d){*degree.get_mut(formula).unwrap()+=1;}}}
  let mut ready:BTreeSet<_>=degree.iter().filter_map(|(c,n)|(*n==0).then_some(*c)).collect();let mut out=Vec::with_capacity(degree.len());
  while let Some(c)=ready.pop_first(){out.push(c);if let Some(children)=self.dependents.get(&c){for child in children{if let Some(n)=degree.get_mut(child){*n-=1;if *n==0{ready.insert(*child);}}}}}
  if out.len()!=degree.len(){return Err(GraphError::Cycle(degree.into_iter().filter_map(|(c,n)|(n>0).then_some(c)).collect()));}Ok(out)
 }
 pub fn affected_cells(&self,changed:&[CellRef],limit:usize)->Result<Vec<CellRef>,GraphError>{
  let mut seen=BTreeSet::new();let mut queue=VecDeque::from(changed.to_vec());while let Some(c)=queue.pop_front(){if !seen.insert(c){continue;}if seen.len()>limit{return Err(GraphError::TooManyDependents{limit});}if let Some(children)=self.dependents.get(&c){queue.extend(children.iter().copied());}}
  let mut out:Vec<_>=changed.iter().copied().filter(|c|seen.contains(c)).collect();out.sort();out.dedup();
  let mut emitted:BTreeSet<_>=out.iter().copied().collect();
  for c in self.topological_order()?{if seen.contains(&c)&&emitted.insert(c){out.push(c);}}
  Ok(out)
 }
 pub fn validate_reverse_edges(&self)->bool{self.dependencies.iter().all(|(f,ds)|ds.iter().all(|d|self.dependents.get(d).is_some_and(|s|s.contains(f))))&&self.dependents.iter().all(|(d,fs)|fs.iter().all(|f|self.dependencies.get(f).is_some_and(|s|s.contains(d))))}
}
#[cfg(test)]mod tests{use super::*;fn c(r:u32)->CellRef{CellRef::new(0,r,0)}
#[test]fn topological_order(){let mut g=DependencyGraph::default();g.set_dependencies(c(2),[c(1)]).unwrap();g.set_dependencies(c(3),[c(2)]).unwrap();let o=g.topological_order().unwrap();assert!(o.iter().position(|v|*v==c(1)).unwrap()<o.iter().position(|v|*v==c(2)).unwrap());}
#[test]fn cycle_rolls_back(){let mut g=DependencyGraph::default();g.set_dependencies(c(2),[c(1)]).unwrap();assert!(matches!(g.set_dependencies(c(1),[c(2)]),Err(GraphError::Cycle(_))));assert_eq!(g.dependencies_of(c(2)).collect::<Vec<_>>(),vec![c(1)]);assert!(g.validate_reverse_edges());}
#[test]fn transitive_invalidation(){let mut g=DependencyGraph::default();g.set_dependencies(c(2),[c(1)]).unwrap();g.set_dependencies(c(3),[c(2)]).unwrap();let a=g.affected_cells(&[c(1)],10).unwrap();assert!(a.contains(&c(1))&&a.contains(&c(2))&&a.contains(&c(3)));}
#[test]fn bounded_invalidation(){let mut g=DependencyGraph::default();g.set_dependencies(c(2),[c(1)]).unwrap();assert_eq!(g.affected_cells(&[c(1)],1),Err(GraphError::TooManyDependents{limit:1}));}
#[test]fn remove_edges(){let mut g=DependencyGraph::default();g.set_dependencies(c(2),[c(1)]).unwrap();g.remove_formula(c(2));assert_eq!(g.dependents_of(c(1)).count(),0);assert!(g.validate_reverse_edges());}
#[test]fn failed_dependency_replacement_restores_previous_edges(){
 let mut g=DependencyGraph::default();g.set_dependencies(c(3),[c(1)]).unwrap();g.set_dependencies(c(1),[c(2)]).unwrap();
 let before=g.clone();assert!(matches!(g.set_dependencies(c(1),[c(3)]),Err(GraphError::Cycle(_))));
 assert_eq!(g,before);assert!(g.validate_reverse_edges());
}
#[test]fn affected_cells_are_unique_and_dependencies_precede_dependents(){
 let mut g=DependencyGraph::default();g.set_dependencies(c(3),[c(1),c(2)]).unwrap();g.set_dependencies(c(4),[c(3)]).unwrap();
 let result=g.affected_cells(&[c(2),c(1),c(1)],10).unwrap();
 assert_eq!(result.iter().filter(|cell|**cell==c(1)).count(),1);
 assert_eq!(result.iter().filter(|cell|**cell==c(2)).count(),1);
 assert!(result.iter().position(|cell|*cell==c(1)).unwrap()<result.iter().position(|cell|*cell==c(3)).unwrap());
 assert!(result.iter().position(|cell|*cell==c(2)).unwrap()<result.iter().position(|cell|*cell==c(3)).unwrap());
 assert!(result.iter().position(|cell|*cell==c(3)).unwrap()<result.iter().position(|cell|*cell==c(4)).unwrap());
}
}