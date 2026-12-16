//! Scenario analysis, goal seeking and bounded sensitivity calculations.
use crate::workbook::{CellInput,FormulaError,Worksheet};
use std::collections::BTreeMap;
pub const MAX_SCENARIOS:usize=256;
pub const MAX_SCENARIO_CELLS:usize=10_000;
pub const MAX_GOAL_ITERATIONS:usize=10_000;
pub const MAX_DATA_TABLE_CELLS:usize=10_000;
#[derive(Debug,Clone,PartialEq)]
pub struct Scenario{
    pub id:u64,
    pub name:String,
    pub description:String,
    pub overrides:BTreeMap<String,CellInput>,
}
#[derive(Debug,Clone,PartialEq)]
pub struct GoalSeekOptions{
    pub target:f64,
    pub initial:f64,
    pub minimum:f64,
    pub maximum:f64,
    pub tolerance:f64,
    pub max_iterations:usize,
}
impl Default for GoalSeekOptions{
    fn default()->Self{
        Self{target:0.0,initial:0.0,minimum:-1_000_000.0,maximum:1_000_000.0,tolerance:1e-8,max_iterations:256}
    }
}
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct GoalSeekResult{
    pub solution:f64,
    pub value:f64,
    pub residual:f64,
    pub iterations:usize,
    pub converged:bool,
}
#[derive(Debug,Clone,PartialEq)]
pub struct SensitivityCell{pub input:f64,pub output:f64,pub delta:f64}
#[derive(Debug,Clone,PartialEq)]
pub struct SensitivityTable{pub values:Vec<SensitivityCell>,pub baseline:f64}
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum WhatIfError{
    InvalidScenario,
    DuplicateScenario,
    MissingScenario,
    TooManyScenarios,
    TooManyCells,
    InvalidGoal,
    NoConvergence,
    Formula(String),
}
impl std::fmt::Display for WhatIfError{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.write_str(match self{
            Self::InvalidScenario=>"scenario name or overrides are invalid",
            Self::DuplicateScenario=>"scenario name already exists",
            Self::MissingScenario=>"scenario does not exist",
            Self::TooManyScenarios=>"scenario count exceeds the configured limit",
            Self::TooManyCells=>"what-if operation exceeds the configured cell limit",
            Self::InvalidGoal=>"goal-seek bounds or target are invalid",
            Self::NoConvergence=>"goal seek did not converge within the iteration limit",
            Self::Formula(_)=>"worksheet formula evaluation failed",
        })
    }
}
impl std::error::Error for WhatIfError{}
#[derive(Debug,Clone,PartialEq,Default)]
pub struct ScenarioManager{
    scenarios:Vec<Scenario>,
    next_id:u64,
}
impl ScenarioManager{
    pub fn scenarios(&self)->&[Scenario]{&self.scenarios}
    pub fn add(&mut self,name:impl Into<String>,description:impl Into<String>,overrides:BTreeMap<String,CellInput>)->Result<u64,WhatIfError>{
        let name=name.into().trim().to_owned();
        let description=description.into();
        if name.is_empty()||name.len()>128||description.len()>4096||overrides.is_empty(){return Err(WhatIfError::InvalidScenario);}
        if overrides.len()>MAX_SCENARIO_CELLS{return Err(WhatIfError::TooManyCells);}
        if self.scenarios.iter().any(|scenario|scenario.name.eq_ignore_ascii_case(&name)){return Err(WhatIfError::DuplicateScenario);}
        if self.scenarios.len()>=MAX_SCENARIOS{return Err(WhatIfError::TooManyScenarios);}
        self.next_id=self.next_id.checked_add(1).ok_or(WhatIfError::TooManyScenarios)?;
        let id=self.next_id;
        self.scenarios.push(Scenario{id,name,description,overrides});
        Ok(id)
    }
    pub fn remove(&mut self,id:u64)->bool{let len=self.scenarios.len();self.scenarios.retain(|scenario|scenario.id!=id);len!=self.scenarios.len()}
    pub fn get(&self,id:u64)->Option<&Scenario>{self.scenarios.iter().find(|scenario|scenario.id==id)}
    pub fn apply(&self,id:u64,sheet:&mut Worksheet)->Result<usize,WhatIfError>{
        let scenario=self.get(id).ok_or(WhatIfError::MissingScenario)?;
        let updates=scenario.overrides.iter().map(|(address,value)|(address.clone(),value.clone())).collect::<Vec<_>>();
        sheet.set_many(updates).map_err(|error|WhatIfError::Formula(error.to_string()))
    }
}
pub fn goal_seek<F>(options:GoalSeekOptions,mut evaluate:F)->Result<GoalSeekResult,WhatIfError>
where F:FnMut(f64)->Result<f64,WhatIfError>{
    if !options.target.is_finite()||!options.initial.is_finite()
        ||!options.minimum.is_finite()||!options.maximum.is_finite()
        ||!options.tolerance.is_finite()||options.tolerance<=0.0
        ||options.minimum>=options.maximum||options.max_iterations==0
        ||options.max_iterations>MAX_GOAL_ITERATIONS
        ||options.initial<options.minimum||options.initial>options.maximum{
        return Err(WhatIfError::InvalidGoal);
    }
    let mut low=options.minimum;
    let mut high=options.maximum;
    let mut low_value=evaluate(low)?-options.target;
    let mut high_value=evaluate(high)?-options.target;
    if !low_value.is_finite()||!high_value.is_finite(){return Err(WhatIfError::InvalidGoal);}
    if low_value.abs()<=options.tolerance{return Ok(result(low,low_value+options.target,options.target,0,true));}
    if high_value.abs()<=options.tolerance{return Ok(result(high,high_value+options.target,options.target,0,true));}
    if low_value.signum()==high_value.signum(){
        let initial_value=evaluate(options.initial)?;
        if !initial_value.is_finite(){return Err(WhatIfError::InvalidGoal);}
        if (initial_value-options.target).abs()<=options.tolerance{
            return Ok(result(options.initial,initial_value,options.target,1,true));
        }
        return Err(WhatIfError::NoConvergence);
    }
    let mut candidate=options.initial.clamp(low,high);
    let mut current_value=evaluate(candidate)?;
    for iteration in 1..=options.max_iterations{
        let residual=current_value-options.target;
        if !residual.is_finite(){return Err(WhatIfError::InvalidGoal);}
        if residual.abs()<=options.tolerance{
            return Ok(result(candidate,current_value,options.target,iteration,true));
        }
        if residual.signum()==low_value.signum(){low=candidate;low_value=residual;}
        else{high=candidate;high_value=residual;}
        let midpoint=(low+high)/2.0;
        let secant=if (high_value-low_value).abs()>f64::EPSILON{
            (low*high_value-high*low_value)/(high_value-low_value)
        }else{midpoint};
        candidate=if secant.is_finite()&&secant>low&&secant<high{secant}else{midpoint};
        current_value=evaluate(candidate)?;
        if !current_value.is_finite(){return Err(WhatIfError::InvalidGoal);}
    }
    Err(WhatIfError::NoConvergence)
}
fn result(solution:f64,value:f64,target:f64,iterations:usize,converged:bool)->GoalSeekResult{
    GoalSeekResult{solution,value,residual:value-target,iterations,converged}
}
pub fn sensitivity_table<F>(
    inputs:&[f64],
    baseline_input:f64,
    mut evaluate:F,
)->Result<SensitivityTable,WhatIfError>
where F:FnMut(f64)->Result<f64,WhatIfError>{
    if inputs.is_empty()||inputs.len()>MAX_DATA_TABLE_CELLS||!baseline_input.is_finite()
        ||inputs.iter().any(|value|!value.is_finite()){
        return Err(WhatIfError::TooManyCells);
    }
    let baseline=evaluate(baseline_input)?;
    if !baseline.is_finite(){return Err(WhatIfError::InvalidGoal);}
    let mut values=Vec::with_capacity(inputs.len());
    for input in inputs{
        let output=evaluate(*input)?;
        if !output.is_finite(){return Err(WhatIfError::InvalidGoal);}
        values.push(SensitivityCell{input:*input,output,delta:output-baseline});
    }
    Ok(SensitivityTable{values,baseline})
}
pub fn two_variable_data_table<F>(
    row_inputs:&[f64],
    column_inputs:&[f64],
    mut evaluate:F,
)->Result<Vec<Vec<f64>>,WhatIfError>
where F:FnMut(f64,f64)->Result<f64,WhatIfError>{
    if row_inputs.is_empty()||column_inputs.is_empty()
        ||row_inputs.len().saturating_mul(column_inputs.len())>MAX_DATA_TABLE_CELLS
        ||row_inputs.iter().chain(column_inputs).any(|value|!value.is_finite()){
        return Err(WhatIfError::TooManyCells);
    }
    let mut output=Vec::with_capacity(column_inputs.len());
    for column in column_inputs{
        let mut row=Vec::with_capacity(row_inputs.len());
        for input in row_inputs{
            let value=evaluate(*input,*column)?;
            if !value.is_finite(){return Err(WhatIfError::InvalidGoal);}
            row.push(value);
        }
        output.push(row);
    }
    Ok(output)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn scenarios_are_named_case_insensitively(){
        let mut manager=ScenarioManager::default();
        manager.add("Optimistic","Growth",BTreeMap::from([("A1".into(),CellInput::Number(10.0))])).unwrap();
        assert_eq!(manager.add("optimistic","Duplicate",BTreeMap::from([("A1".into(),CellInput::Number(20.0))])),Err(WhatIfError::DuplicateScenario));
    }
    #[test]
    fn scenario_application_uses_atomic_worksheet_batch(){
        let mut manager=ScenarioManager::default();
        let id=manager.add("Budget","",BTreeMap::from([("A1".into(),CellInput::Number(10.0)),("B1".into(),CellInput::Number(20.0))])).unwrap();
        let mut sheet=Worksheet::new("Scenario");
        assert_eq!(manager.apply(id,&mut sheet).unwrap(),2);
        assert_eq!(sheet.input("B1").unwrap(),CellInput::Number(20.0));
    }
    #[test]
    fn rejects_invalid_and_oversized_scenarios(){
        let mut manager=ScenarioManager::default();
        assert_eq!(manager.add("","",BTreeMap::new()),Err(WhatIfError::InvalidScenario));
        let large=(0..MAX_SCENARIO_CELLS+1).map(|index|(format!("A{}",index+1),CellInput::Number(1.0))).collect();
        assert_eq!(manager.add("Large","",large),Err(WhatIfError::TooManyCells));
    }
    #[test]
    fn goal_seek_solves_a_linear_target(){
        let result=goal_seek(GoalSeekOptions{target:25.0,initial:1.0,minimum:0.0,maximum:10.0,tolerance:1e-9,max_iterations:100},|x|Ok(x*5.0)).unwrap();
        assert!((result.solution-5.0).abs()<1e-8);
        assert!(result.converged);
    }
    #[test]
    fn goal_seek_solves_a_nonlinear_target(){
        let result=goal_seek(GoalSeekOptions{target:9.0,initial:1.0,minimum:0.0,maximum:10.0,tolerance:1e-8,max_iterations:100},|x|Ok(x*x)).unwrap();
        assert!((result.solution-3.0).abs()<1e-6);
    }
    #[test]
    fn goal_seek_returns_exact_endpoint_when_already_solved(){
        let result=goal_seek(GoalSeekOptions{target:0.0,minimum:0.0,maximum:10.0,..GoalSeekOptions::default()},|x|Ok(x)).unwrap();
        assert_eq!(result.solution,0.0);
    }
    #[test]
    fn goal_seek_rejects_unbracketed_or_invalid_bounds(){
        assert_eq!(goal_seek(GoalSeekOptions{target:100.0,minimum:0.0,maximum:1.0,..GoalSeekOptions::default()},|x|Ok(x)),Err(WhatIfError::NoConvergence));
        assert_eq!(goal_seek(GoalSeekOptions{minimum:10.0,maximum:0.0,..GoalSeekOptions::default()},|x|Ok(x)),Err(WhatIfError::InvalidGoal));
    }
    #[test]
    fn goal_seek_stops_after_the_iteration_budget(){
        assert_eq!(goal_seek(GoalSeekOptions{target:2.0,minimum:0.0,maximum:10.0,max_iterations:1,..GoalSeekOptions::default()},|x|Ok(x*x)),Err(WhatIfError::NoConvergence));
    }
    #[test]
    fn sensitivity_table_reports_delta_from_baseline(){
        let table=sensitivity_table(&[1.0,2.0,3.0],2.0,|x|Ok(x*10.0)).unwrap();
        assert_eq!(table.baseline,20.0);
        assert_eq!(table.values[2].delta,10.0);
    }
    #[test]
    fn two_variable_table_is_a_bounded_matrix(){
        let table=two_variable_data_table(&[1.0,2.0],&[10.0,20.0],|x,y|Ok(x*y)).unwrap();
        assert_eq!(table,vec![vec![10.0,20.0],vec![20.0,40.0]]);
    }
    #[test]
    fn data_tables_reject_non_finite_inputs_and_oversized_products(){
        assert_eq!(two_variable_data_table(&[f64::NAN],&[1.0],|x,y|Ok(x+y)),Err(WhatIfError::TooManyCells));
        assert_eq!(two_variable_data_table(&vec![1.0;MAX_DATA_TABLE_CELLS],&[1.0,2.0],|x,y|Ok(x+y)),Err(WhatIfError::TooManyCells));
    }
}
