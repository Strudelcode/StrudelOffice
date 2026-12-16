//! Deterministic what-if scenario engine for spreadsheet models.
//! Scenarios store changed inputs only; unchanged workbook cells are not copied.

use std::collections::{BTreeMap, BTreeSet};

pub const MAX_SCENARIOS: usize = 1_000;
pub const MAX_CHANGES_PER_SCENARIO: usize = 100_000;
pub const MAX_LABEL_BYTES: usize = 128;

#[derive(Clone, Debug, PartialEq)]
pub enum ScenarioValue { Empty, Number(f64), Text(String), Boolean(bool) }

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CellAddress { pub sheet: u32, pub row: u32, pub column: u32 }

impl CellAddress {
    pub fn new(sheet:u32,row:u32,column:u32)->Self { Self{sheet,row,column} }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScenarioChange { pub address:CellAddress, pub value:ScenarioValue }

#[derive(Clone, Debug, PartialEq)]
pub struct Scenario {
    pub id:u64,
    pub name:String,
    pub description:String,
    pub changes:BTreeMap<CellAddress,ScenarioValue>,
    pub baseline_revision:u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScenarioError { EmptyName, DuplicateName, MissingScenario, ResourceLimit, InvalidNumber, InvalidBaseline, DuplicateAddress }

#[derive(Clone, Debug, Default)]
pub struct ScenarioBook { next_id:u64, scenarios:BTreeMap<u64,Scenario> }

impl ScenarioBook {
    pub fn new()->Self { Self{next_id:1,scenarios:BTreeMap::new()} }
    pub fn len(&self)->usize { self.scenarios.len() }
    pub fn is_empty(&self)->bool { self.scenarios.is_empty() }
    pub fn iter(&self)->impl Iterator<Item=&Scenario> { self.scenarios.values() }
    pub fn create(&mut self,name:&str,description:&str,baseline_revision:u64)->Result<u64,ScenarioError> {
        let name=name.trim();
        if name.is_empty(){return Err(ScenarioError::EmptyName);}
        if name.len()>MAX_LABEL_BYTES||description.len()>2_048{return Err(ScenarioError::ResourceLimit);}
        if self.scenarios.len()>=MAX_SCENARIOS{return Err(ScenarioError::ResourceLimit);}
        if self.scenarios.values().any(|item|item.name.eq_ignore_ascii_case(name)){return Err(ScenarioError::DuplicateName);}
        let id=self.next_id.max(1);
        self.next_id=self.next_id.checked_add(1).ok_or(ScenarioError::ResourceLimit)?;
        self.scenarios.insert(id,Scenario{id,name:name.to_owned(),description:description.to_owned(),changes:BTreeMap::new(),baseline_revision});
        Ok(id)
    }
    pub fn get(&self,id:u64)->Option<&Scenario>{self.scenarios.get(&id)}
    pub fn remove(&mut self,id:u64)->Result<Scenario,ScenarioError>{self.scenarios.remove(&id).ok_or(ScenarioError::MissingScenario)}
    pub fn rename(&mut self,id:u64,name:&str)->Result<(),ScenarioError>{
        let name=name.trim(); if name.is_empty(){return Err(ScenarioError::EmptyName);}
        if self.scenarios.values().any(|item|item.id!=id&&item.name.eq_ignore_ascii_case(name)){return Err(ScenarioError::DuplicateName);}
        let item=self.scenarios.get_mut(&id).ok_or(ScenarioError::MissingScenario)?;
        if name.len()>MAX_LABEL_BYTES{return Err(ScenarioError::ResourceLimit);}
        item.name=name.to_owned();Ok(())
    }
    pub fn set_change(&mut self,id:u64,address:CellAddress,value:ScenarioValue)->Result<(),ScenarioError>{
        validate_value(&value)?;
        let item=self.scenarios.get_mut(&id).ok_or(ScenarioError::MissingScenario)?;
        if !item.changes.contains_key(&address)&&item.changes.len()>=MAX_CHANGES_PER_SCENARIO{return Err(ScenarioError::ResourceLimit);}
        item.changes.insert(address,value);Ok(())
    }
    pub fn remove_change(&mut self,id:u64,address:&CellAddress)->Result<bool,ScenarioError>{
        let item=self.scenarios.get_mut(&id).ok_or(ScenarioError::MissingScenario)?;
        Ok(item.changes.remove(address).is_some())
    }
    pub fn clear_changes(&mut self,id:u64)->Result<(),ScenarioError>{
        self.scenarios.get_mut(&id).ok_or(ScenarioError::MissingScenario)?.changes.clear();Ok(())
    }
    pub fn apply<'a>(&self,id:u64,baseline:&'a BTreeMap<CellAddress,ScenarioValue>,revision:u64)->Result<ScenarioOverlay<'a>,ScenarioError>{
        let scenario=self.scenarios.get(&id).ok_or(ScenarioError::MissingScenario)?;
        if scenario.baseline_revision!=revision{return Err(ScenarioError::InvalidBaseline);}
        Ok(ScenarioOverlay{baseline,changes:&scenario.changes})
    }
    pub fn compare(&self,left:u64,right:u64)->Result<ScenarioDiff,ScenarioError>{
        let left=self.scenarios.get(&left).ok_or(ScenarioError::MissingScenario)?;
        let right=self.scenarios.get(&right).ok_or(ScenarioError::MissingScenario)?;
        let addresses:BTreeSet<CellAddress>=left.changes.keys().chain(right.changes.keys()).cloned().collect();
        let mut differences=Vec::new();
        for address in addresses {
            let a=left.changes.get(&address);let b=right.changes.get(&address);
            if a!=b{differences.push(ScenarioDifference{address,left:a.cloned(),right:b.cloned()});}
        }
        Ok(ScenarioDiff{left_name:left.name.clone(),right_name:right.name.clone(),differences})
    }
}

fn validate_value(value:&ScenarioValue)->Result<(),ScenarioError>{
    match value{
        ScenarioValue::Number(number) if !number.is_finite()=>Err(ScenarioError::InvalidNumber),
        ScenarioValue::Text(text) if text.len()>32_768=>Err(ScenarioError::ResourceLimit),
        _=>Ok(())
    }
}

pub struct ScenarioOverlay<'a>{baseline:&'a BTreeMap<CellAddress,ScenarioValue>,changes:&'a BTreeMap<CellAddress,ScenarioValue>}
impl ScenarioOverlay<'_>{
    pub fn get(&self,address:&CellAddress)->Option<&ScenarioValue>{self.changes.get(address).or_else(||self.baseline.get(address))}
    pub fn changed_cells(&self)->usize{self.changes.len()}
    pub fn iter(&self)->impl Iterator<Item=(&CellAddress,&ScenarioValue)>{
        self.baseline.iter().filter(|(address,_)|!self.changes.contains_key(*address)).chain(self.changes.iter())
    }
}

#[derive(Clone,Debug,PartialEq)]
pub struct ScenarioDifference{pub address:CellAddress,pub left:Option<ScenarioValue>,pub right:Option<ScenarioValue>}
#[derive(Clone,Debug,PartialEq)]
pub struct ScenarioDiff{pub left_name:String,pub right_name:String,pub differences:Vec<ScenarioDifference>}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SensitivityDirection{Increase,Decrease,Both}
#[derive(Clone,Debug,PartialEq)]
pub struct SensitivityPoint{pub input:f64,pub output:f64,pub delta:f64,pub percent_delta:Option<f64>}
#[derive(Clone,Debug,PartialEq)]
pub struct SensitivitySeries{pub baseline_input:f64,pub baseline_output:f64,pub points:Vec<SensitivityPoint>}

pub fn sensitivity<F>(baseline_input:f64,baseline_output:f64,steps:&[f64],direction:SensitivityDirection,mut evaluate:F)->Result<SensitivitySeries,ScenarioError>
where F:FnMut(f64)->Option<f64>{
    if !baseline_input.is_finite()||!baseline_output.is_finite()||steps.len()>10_000{return Err(ScenarioError::InvalidNumber);}
    let mut points=Vec::new();
    for step in steps{
        if !step.is_finite()||*step<0.0{return Err(ScenarioError::InvalidNumber);}
        let mut candidates=Vec::new();
        match direction{
            SensitivityDirection::Increase=>candidates.push(baseline_input+step),
            SensitivityDirection::Decrease=>candidates.push(baseline_input-step),
            SensitivityDirection::Both=>{candidates.push(baseline_input-step);if *step!=0.0{candidates.push(baseline_input+step);}}
        }
        for input in candidates{
            let Some(output)=evaluate(input) else{continue};
            if !output.is_finite(){continue;}
            let delta=output-baseline_output;
            let percent_delta=if baseline_output==0.0{None}else{Some(delta/baseline_output*100.0)};
            points.push(SensitivityPoint{input,output,delta,percent_delta});
        }
    }
    points.sort_by(|a,b|a.input.partial_cmp(&b.input).unwrap_or(std::cmp::Ordering::Equal));
    Ok(SensitivitySeries{baseline_input,baseline_output,points})
}

pub fn merge_scenarios(book:&mut ScenarioBook,source:u64,target:u64,overwrite:bool)->Result<usize,ScenarioError>{
    let source=book.get(source).ok_or(ScenarioError::MissingScenario)?.changes.clone();
    let target=book.scenarios.get_mut(&target).ok_or(ScenarioError::MissingScenario)?;
    let mut merged=0;
    for (address,value) in source{
        if overwrite||!target.changes.contains_key(&address){
            if target.changes.len()>=MAX_CHANGES_PER_SCENARIO&&!target.changes.contains_key(&address){return Err(ScenarioError::ResourceLimit);}
            target.changes.insert(address,value);merged+=1;
        }
    }
    Ok(merged)
}

#[cfg(test)]
mod tests{
    use super::*;
    fn address(row:u32)->CellAddress{CellAddress::new(0,row,0)}
    #[test]fn overlay_does_not_mutate_baseline(){
        let baseline=BTreeMap::from([(address(1),ScenarioValue::Number(10.0))]);
        let mut book=ScenarioBook::new();let id=book.create("Optimistic","",4).unwrap();
        book.set_change(id,address(1),ScenarioValue::Number(12.0)).unwrap();
        let overlay=book.apply(id,&baseline,4).unwrap();
        assert_eq!(overlay.get(&address(1)),Some(&ScenarioValue::Number(12.0)));
        assert_eq!(baseline.get(&address(1)),Some(&ScenarioValue::Number(10.0)));
    }
    #[test]fn stale_scenario_is_rejected(){
        let baseline=BTreeMap::new();let mut book=ScenarioBook::new();let id=book.create("Case","",3).unwrap();
        assert!(matches!(book.apply(id,&baseline,4),Err(ScenarioError::InvalidBaseline)));
    }
    #[test]fn comparison_reports_only_differences(){
        let mut book=ScenarioBook::new();let a=book.create("A","",1).unwrap();let b=book.create("B","",1).unwrap();
        book.set_change(a,address(1),ScenarioValue::Number(1.0)).unwrap();
        book.set_change(b,address(1),ScenarioValue::Number(2.0)).unwrap();
        assert_eq!(book.compare(a,b).unwrap().differences.len(),1);
    }
    #[test]fn sensitivity_supports_both_directions(){
        let result=sensitivity(10.0,100.0,&[1.0,2.0],SensitivityDirection::Both,|input|Some(input*10.0)).unwrap();
        assert_eq!(result.points.len(),4);
        assert_eq!(result.points[0].input,8.0);
    }
    #[test]fn duplicate_scenario_names_are_rejected(){
        let mut book=ScenarioBook::new();book.create("Budget","",1).unwrap();
        assert_eq!(book.create("budget","",1),Err(ScenarioError::DuplicateName));
    }
    #[test]fn non_finite_values_are_rejected(){
        let mut book=ScenarioBook::new();let id=book.create("Test","",1).unwrap();
        assert_eq!(book.set_change(id,address(1),ScenarioValue::Number(f64::NAN)),Err(ScenarioError::InvalidNumber));
    }
}
