//! Deterministic resource policy shared by all StrudelOffice applications.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum Activity{Focused,Visible,Minimized,Background}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum Pressure{Normal,Constrained,Critical}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum WorkKind{InputFeedback,VisibleLayout,FormulaCalculation,Thumbnail,Autosave,Indexing,Maintenance}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct RuntimeConditions{pub activity:Activity,pub pressure:Pressure,pub on_battery:bool,pub thermal_throttling:bool}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub struct WorkBudget{pub max_items:u16,pub max_milliseconds:u16,pub allow_parallel:bool,pub may_allocate_cache:bool}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]pub enum WorkDecision{Run(WorkBudget),Defer}
pub fn decide(kind:WorkKind,c:RuntimeConditions)->WorkDecision{
 use Activity::*;use Pressure::*;
 if c.pressure==Critical{return match kind{WorkKind::InputFeedback|WorkKind::VisibleLayout=>WorkDecision::Run(WorkBudget{max_items:8,max_milliseconds:2,allow_parallel:false,may_allocate_cache:false}),WorkKind::Autosave=>WorkDecision::Run(WorkBudget{max_items:1,max_milliseconds:4,allow_parallel:false,may_allocate_cache:false}),_=>WorkDecision::Defer};}
 if matches!(c.activity,Background|Minimized)&&matches!(kind,WorkKind::Thumbnail|WorkKind::Indexing|WorkKind::Maintenance){return WorkDecision::Defer;}
 let mut b=match kind{WorkKind::InputFeedback=>WorkBudget{max_items:32,max_milliseconds:3,allow_parallel:false,may_allocate_cache:false},WorkKind::VisibleLayout=>WorkBudget{max_items:64,max_milliseconds:5,allow_parallel:false,may_allocate_cache:false},WorkKind::FormulaCalculation=>WorkBudget{max_items:256,max_milliseconds:8,allow_parallel:c.activity==Focused,may_allocate_cache:false},WorkKind::Thumbnail=>WorkBudget{max_items:4,max_milliseconds:6,allow_parallel:false,may_allocate_cache:true},WorkKind::Autosave=>WorkBudget{max_items:1,max_milliseconds:5,allow_parallel:false,may_allocate_cache:false},WorkKind::Indexing=>WorkBudget{max_items:128,max_milliseconds:8,allow_parallel:false,may_allocate_cache:false},WorkKind::Maintenance=>WorkBudget{max_items:32,max_milliseconds:4,allow_parallel:false,may_allocate_cache:false}};
 if c.pressure==Constrained{b.max_items=(b.max_items/4).max(1);b.max_milliseconds=(b.max_milliseconds/2).max(1);b.allow_parallel=false;b.may_allocate_cache=false;}
 if c.on_battery||c.thermal_throttling{b.max_items=(b.max_items/2).max(1);b.allow_parallel=false;}WorkDecision::Run(b)
}
#[cfg(test)]mod tests{use super::*;fn c(a:Activity,p:Pressure)->RuntimeConditions{RuntimeConditions{activity:a,pressure:p,on_battery:false,thermal_throttling:false}}
#[test]fn input_survives_critical(){assert!(matches!(decide(WorkKind::InputFeedback,c(Activity::Focused,Pressure::Critical)),WorkDecision::Run(_)));}
#[test]fn minimized_indexing_deferred(){assert_eq!(decide(WorkKind::Indexing,c(Activity::Minimized,Pressure::Normal)),WorkDecision::Defer);}
#[test]fn critical_thumbnail_deferred(){assert_eq!(decide(WorkKind::Thumbnail,c(Activity::Focused,Pressure::Critical)),WorkDecision::Defer);}
#[test]fn constrained_budget_reduced(){if let(WorkDecision::Run(a),WorkDecision::Run(b))=(decide(WorkKind::FormulaCalculation,c(Activity::Focused,Pressure::Normal)),decide(WorkKind::FormulaCalculation,c(Activity::Focused,Pressure::Constrained))){assert!(b.max_items<a.max_items);assert!(!b.allow_parallel);}}
#[test]fn battery_disables_parallel(){let x=RuntimeConditions{on_battery:true,..c(Activity::Focused,Pressure::Normal)};if let WorkDecision::Run(b)=decide(WorkKind::FormulaCalculation,x){assert!(!b.allow_parallel);}}
#[test]fn critical_autosave_allowed(){assert!(matches!(decide(WorkKind::Autosave,c(Activity::Background,Pressure::Critical)),WorkDecision::Run(_)));}}
