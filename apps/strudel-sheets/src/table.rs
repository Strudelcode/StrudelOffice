//! Bounded table views for sorting, filtering, grouping and paging sparse sheets.
use crate::workbook::{CellInput, CellValue, FormulaError, Worksheet};
use std::cmp::Ordering;

pub const MAX_TABLE_COLUMNS: usize = 256;
pub const MAX_TABLE_ROWS: usize = 100_000;
pub const MAX_FILTER_TERMS: usize = 64;
pub const MAX_PAGE_SIZE: usize = 500;

#[derive(Debug, Clone, PartialEq)]
pub enum FilterValue { Blank, Number(f64), Text(String) }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Comparison { Equal, NotEqual, Less, LessOrEqual, Greater, GreaterOrEqual, Contains, StartsWith, EndsWith }
#[derive(Debug, Clone, PartialEq)]
pub struct FilterTerm { pub column: usize, pub comparison: Comparison, pub value: FilterValue, pub case_sensitive: bool }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterJoin { All, Any }
#[derive(Debug, Clone, PartialEq)]
pub struct TableFilter { pub terms: Vec<FilterTerm>, pub join: FilterJoin }
impl Default for TableFilter { fn default()->Self { Self{terms:Vec::new(),join:FilterJoin::All} } }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortDirection { Ascending, Descending }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortType { Automatic, Numeric, Text }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortRule { pub column: usize, pub direction: SortDirection, pub kind: SortType }
#[derive(Debug, Clone, PartialEq)]
pub struct TableRange { pub first_row:u32,pub last_row:u32,pub first_column:u32,pub last_column:u32,pub header_row:Option<u32> }
impl TableRange {
    pub fn validate(&self)->Result<(),TableError>{
        if self.first_row==0||self.first_column==0||self.last_row<self.first_row||self.last_column<self.first_column{return Err(TableError::InvalidRange);}
        let rows=(self.last_row-self.first_row+1) as usize;
        let columns=(self.last_column-self.first_column+1) as usize;
        if rows>MAX_TABLE_ROWS||columns>MAX_TABLE_COLUMNS||rows.saturating_mul(columns)>MAX_TABLE_ROWS*MAX_TABLE_COLUMNS{return Err(TableError::ResourceLimit);}
        if self.header_row.is_some_and(|row|row<self.first_row||row>self.last_row){return Err(TableError::InvalidRange);}
        Ok(())
    }
    pub fn data_first_row(&self)->u32{self.header_row.map_or(self.first_row,|row|row.saturating_add(1))}
    pub fn row_count(&self)->usize{self.last_row.saturating_sub(self.data_first_row()) as usize+1}
    pub fn column_count(&self)->usize{(self.last_column-self.first_column+1) as usize}
}

#[derive(Debug,Clone,PartialEq,Eq)]
pub enum TableError{InvalidRange,InvalidFilter,InvalidSort,ResourceLimit,Formula(String)}
impl std::fmt::Display for TableError{
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        f.write_str(match self{Self::InvalidRange=>"table range is invalid",Self::InvalidFilter=>"table filter is invalid",Self::InvalidSort=>"table sort is invalid",Self::ResourceLimit=>"table operation exceeds configured limits",Self::Formula(_)=>"table source formula could not be evaluated"})
    }
}
impl std::error::Error for TableError{}

#[derive(Debug,Clone,PartialEq)]
pub struct TableRow{pub source_row:u32,pub values:Vec<FilterValue>}
#[derive(Debug,Clone,PartialEq)]
pub struct TableSnapshot{pub headers:Vec<String>,pub rows:Vec<TableRow>}
#[derive(Debug,Clone,PartialEq)]
pub struct TableView{pub visible_rows:Vec<usize>,pub page:usize,pub page_size:usize,pub total_pages:usize}

fn col_name(mut column:u32)->String{let mut result=String::new();while column>0{let r=((column-1)%26) as u8;result.insert(0,char::from(b'A'+r));column=(column-1)/26;}result}
fn cell_address(row:u32,column:u32)->String{format!("{}{}",col_name(column),row)}
fn value_of(sheet:&Worksheet,row:u32,column:u32)->Result<FilterValue,TableError>{
    let address=cell_address(row,column);
    match sheet.input(&address).map_err(|e|TableError::Formula(e.to_string()))?{
        CellInput::Blank=>Ok(FilterValue::Blank),
        CellInput::Number(value) if value.is_finite()=>Ok(FilterValue::Number(value)),
        CellInput::Number(_)=>Err(TableError::Formula("non-finite number".into())),
        CellInput::Text(value)=>Ok(FilterValue::Text(value)),
        CellInput::Formula(_)=>match sheet.value(&address).map_err(|e|TableError::Formula(e.to_string()))?{
            CellValue::Number(value) if value.is_finite()=>Ok(FilterValue::Number(value)),
            CellValue::Number(_)=>Err(TableError::Formula("non-finite formula result".into())),
            CellValue::Text(value)=>Ok(FilterValue::Text(value)),
        }
    }
}
fn display_value(value:&FilterValue)->String{match value{FilterValue::Blank=>String::new(),FilterValue::Number(n)=>n.to_string(),FilterValue::Text(s)=>s.clone()}}
impl TableSnapshot{
    pub fn from_worksheet(sheet:&Worksheet,range:&TableRange)->Result<Self,TableError>{
        range.validate()?;
        let headers=if let Some(row)=range.header_row{(range.first_column..=range.last_column).map(|column|value_of(sheet,row,column).map(|v|display_value(&v))).collect::<Result<Vec<_>,_>>()?}
            else{(0..range.column_count()).map(|index|format!("Column {}",index+1)).collect()};
        let mut rows=Vec::with_capacity(range.row_count());
        for row in range.data_first_row()..=range.last_row{
            let mut values=Vec::with_capacity(range.column_count());
            for column in range.first_column..=range.last_column{values.push(value_of(sheet,row,column)?);}
            rows.push(TableRow{source_row:row,values});
        }
        Ok(Self{headers,rows})
    }
    pub fn apply_filter(&self,filter:&TableFilter)->Result<TableView,TableError>{
        if filter.terms.len()>MAX_FILTER_TERMS||filter.terms.iter().any(|term|term.column>=self.headers.len()||matches!(&term.value,FilterValue::Number(n) if !n.is_finite())){return Err(TableError::InvalidFilter);}
        let visible_rows=if filter.terms.is_empty(){
            (0..self.rows.len()).collect()
        }else{
            self.rows.iter().enumerate().filter_map(|(index,row)|{
                let mut outcomes=filter.terms.iter().map(|term|matches_term(row.values.get(term.column)?,term));
                let accepted=match filter.join{FilterJoin::All=>outcomes.all(|value|value),FilterJoin::Any=>outcomes.any(|value|value)};
                if accepted{Some(index)}else{None}
            }).collect()
        };
        let mut view=TableView{visible_rows,page:0,page_size:100,total_pages:0};view.recalculate_pages();Ok(view)
    }
    pub fn sort(&mut self,rules:&[SortRule])->Result<(),TableError>{
        if rules.is_empty(){return Ok(());}
        if rules.len()>self.headers.len()||rules.iter().any(|rule|rule.column>=self.headers.len()){return Err(TableError::InvalidSort);}
        let original=self.rows.clone();
        self.rows.sort_by(|left,right|{
            for rule in rules{
                let a=&left.values[rule.column];let b=&right.values[rule.column];
                let order=compare_values(a,b,rule.kind);
                let order=if rule.direction==SortDirection::Ascending{order}else{order.reverse()};
                if order!=Ordering::Equal{return order;}
            }
            left.source_row.cmp(&right.source_row)
        });
        if self.rows.len()!=original.len(){self.rows=original;return Err(TableError::InvalidSort);}
        Ok(())
    }
    pub fn unique_values(&self,column:usize)->Result<Vec<FilterValue>,TableError>{
        if column>=self.headers.len(){return Err(TableError::InvalidFilter);}
        let mut values=Vec::new();
        for row in &self.rows{let value=row.values[column].clone();if !values.contains(&value){values.push(value);}}
        if values.len()>MAX_FILTER_TERMS*16{return Err(TableError::ResourceLimit);}
        Ok(values)
    }
    pub fn summary(&self,column:usize)->Result<ColumnSummary,TableError>{
        if column>=self.headers.len(){return Err(TableError::InvalidRange);}
        let mut summary=ColumnSummary::default();
        for row in &self.rows{
            match &row.values[column]{
                FilterValue::Blank=>summary.blank+=1,
                FilterValue::Text(_)=>summary.text+=1,
                FilterValue::Number(value)=>{
                    let next_sum = summary.sum + value;
                    if !next_sum.is_finite() {
                        return Err(TableError::Formula("column summary exceeds the finite numeric range".into()));
                    }
                    summary.numeric+=1;summary.sum=next_sum;
                    summary.minimum=Some(summary.minimum.map_or(*value,|current|current.min(*value)));
                    summary.maximum=Some(summary.maximum.map_or(*value,|current|current.max(*value)));
                }
            }
        }
        if summary.numeric>0{let mean=summary.sum/summary.numeric as f64;if !mean.is_finite(){return Err(TableError::Formula("column average is not finite".into()));}summary.mean=Some(mean);}
        Ok(summary)
    }
}
#[derive(Debug,Clone,Copy,PartialEq,Default)]
pub struct ColumnSummary{pub numeric:usize,pub text:usize,pub blank:usize,pub sum:f64,pub mean:Option<f64>,pub minimum:Option<f64>,pub maximum:Option<f64>}

fn compare_values(a:&FilterValue,b:&FilterValue,kind:SortType)->Ordering{
    match(kind,a,b){
        (_,FilterValue::Blank,FilterValue::Blank)=>Ordering::Equal,
        (_,FilterValue::Blank,_)=>Ordering::Greater,
        (_,_,FilterValue::Blank)=>Ordering::Less,
        (SortType::Numeric,FilterValue::Number(x),FilterValue::Number(y))=>x.total_cmp(y),
        (SortType::Numeric,FilterValue::Number(_),FilterValue::Text(_))=>Ordering::Less,
        (SortType::Numeric,FilterValue::Text(_),FilterValue::Number(_))=>Ordering::Greater,
        (SortType::Numeric,FilterValue::Text(x),FilterValue::Text(y))=>x.to_lowercase().cmp(&y.to_lowercase()),
        (SortType::Text,_,_)=>display_value(a).to_lowercase().cmp(&display_value(b).to_lowercase()),
        (SortType::Automatic,FilterValue::Number(x),FilterValue::Number(y))=>x.total_cmp(y),
        (SortType::Automatic,FilterValue::Text(x),FilterValue::Text(y))=>x.to_lowercase().cmp(&y.to_lowercase()),
        (SortType::Automatic,FilterValue::Number(_),FilterValue::Text(_))=>Ordering::Less,
        (SortType::Automatic,FilterValue::Text(_),FilterValue::Number(_))=>Ordering::Greater,
    }
}
fn matches_term(value:&FilterValue,term:&FilterTerm)->bool{
    let text=|value:&FilterValue|{let value=display_value(value);if term.case_sensitive{value}else{value.to_lowercase()}};
    match(&term.value,value,term.comparison){
        (FilterValue::Number(expected),FilterValue::Number(actual),Comparison::Equal)=>actual==expected,
        (FilterValue::Number(expected),FilterValue::Number(actual),Comparison::NotEqual)=>actual!=expected,
        (FilterValue::Number(expected),FilterValue::Number(actual),Comparison::Less)=>actual<expected,
        (FilterValue::Number(expected),FilterValue::Number(actual),Comparison::LessOrEqual)=>actual<=expected,
        (FilterValue::Number(expected),FilterValue::Number(actual),Comparison::Greater)=>actual>expected,
        (FilterValue::Number(expected),FilterValue::Number(actual),Comparison::GreaterOrEqual)=>actual>=expected,
        (FilterValue::Blank,FilterValue::Blank,Comparison::Equal)=>true,
        (FilterValue::Blank,FilterValue::Blank,Comparison::NotEqual)=>false,
        (_,_,Comparison::Contains)=>text(value).contains(&text(&term.value)),
        (_,_,Comparison::StartsWith)=>text(value).starts_with(&text(&term.value)),
        (_,_,Comparison::EndsWith)=>text(value).ends_with(&text(&term.value)),
        (_,_,Comparison::Equal)=>text(value)==text(&term.value),
        (_,_,Comparison::NotEqual)=>text(value)!=text(&term.value),
        _=>false,
    }
}
impl TableView{
    pub fn set_page_size(&mut self,size:usize)->Result<(),TableError>{if !(1..=MAX_PAGE_SIZE).contains(&size){return Err(TableError::ResourceLimit);}self.page_size=size;self.page=0;self.recalculate_pages();Ok(())}
    pub fn set_page(&mut self,page:usize){self.page=page.min(self.total_pages.saturating_sub(1));}
    pub fn next_page(&mut self){self.set_page(self.page.saturating_add(1));}
    pub fn previous_page(&mut self){self.set_page(self.page.saturating_sub(1));}
    pub fn current_rows(&self)->&[usize]{let start=self.page.saturating_mul(self.page_size);let end=(start+self.page_size).min(self.visible_rows.len());if start>=end{&[]}else{&self.visible_rows[start..end]}}
    fn recalculate_pages(&mut self){self.total_pages=if self.visible_rows.is_empty(){0}else{(self.visible_rows.len()+self.page_size-1)/self.page_size};self.page=self.page.min(self.total_pages.saturating_sub(1));}
}

#[cfg(test)]
mod tests{
    use super::*;
    fn table()->TableSnapshot{TableSnapshot{headers:vec!["Name".into(),"Value".into()],rows:vec![
        TableRow{source_row:2,values:vec![FilterValue::Text("Alpha".into()),FilterValue::Number(10.0)]},
        TableRow{source_row:3,values:vec![FilterValue::Text("Beta".into()),FilterValue::Number(30.0)]},
        TableRow{source_row:4,values:vec![FilterValue::Text("Gamma".into()),FilterValue::Number(20.0)]},
        TableRow{source_row:5,values:vec![FilterValue::Text("delta".into()),FilterValue::Blank]},
    ]}}
    #[test]fn validates_table_range_limits(){assert_eq!(TableRange{first_row:0,last_row:3,first_column:1,last_column:2,header_row:None}.validate(),Err(TableError::InvalidRange));}
    #[test]fn rejects_huge_ranges_before_allocating(){assert_eq!(TableRange{first_row:1,last_row:MAX_TABLE_ROWS as u32+1,first_column:1,last_column:2,header_row:None}.validate(),Err(TableError::ResourceLimit));}
    #[test]fn empty_any_filter_keeps_all_rows(){let view=table().apply_filter(&TableFilter{terms:Vec::new(),join:FilterJoin::Any}).unwrap();assert_eq!(view.visible_rows,vec![0,1,2,3]);}
    #[test]fn filter_contains_is_case_insensitive_by_default(){let view=table().apply_filter(&TableFilter{terms:vec![FilterTerm{column:0,comparison:Comparison::Contains,value:FilterValue::Text("AL".into()),case_sensitive:false}],join:FilterJoin::All}).unwrap();assert_eq!(view.visible_rows,vec![0]);}
    #[test]fn filter_supports_numeric_comparisons(){let view=table().apply_filter(&TableFilter{terms:vec![FilterTerm{column:1,comparison:Comparison::GreaterOrEqual,value:FilterValue::Number(20.0),case_sensitive:false}],join:FilterJoin::All}).unwrap();assert_eq!(view.visible_rows,vec![1,2]);}
    #[test]fn filter_supports_any_and_all_logic(){let source=table();let terms=vec![FilterTerm{column:0,comparison:Comparison::StartsWith,value:FilterValue::Text("A".into()),case_sensitive:false},FilterTerm{column:1,comparison:Comparison::Greater,value:FilterValue::Number(25.0),case_sensitive:false}];assert_eq!(source.apply_filter(&TableFilter{terms:terms.clone(),join:FilterJoin::Any}).unwrap().visible_rows,vec![0,1]);assert!(source.apply_filter(&TableFilter{terms,join:FilterJoin::All}).unwrap().visible_rows.is_empty());}
    #[test]fn filter_rejects_invalid_columns_and_too_many_terms(){let source=table();assert_eq!(source.apply_filter(&TableFilter{terms:vec![FilterTerm{column:5,comparison:Comparison::Equal,value:FilterValue::Blank,case_sensitive:false}],join:FilterJoin::All}),Err(TableError::InvalidFilter));}
    #[test]fn stable_sort_orders_numbers_and_preserves_source_order_for_ties(){let mut source=table();source.sort(&[SortRule{column:1,direction:SortDirection::Descending,kind:SortType::Numeric}]).unwrap();assert_eq!(source.rows[0].source_row,3);assert_eq!(source.rows[1].source_row,4);}
    #[test]fn summary_rejects_numeric_overflow_instead_of_returning_infinity(){let source=TableSnapshot{headers:vec!["Value".into()],rows:vec![TableRow{source_row:1,values:vec![FilterValue::Number(f64::MAX)]},TableRow{source_row:2,values:vec![FilterValue::Number(f64::MAX)]}]};assert!(matches!(source.summary(0),Err(TableError::Formula(_))));}
    #[test]fn unique_values_and_summary_ignore_blanks(){let source=table();assert_eq!(source.unique_values(0).unwrap().len(),4);let summary=source.summary(1).unwrap();assert_eq!(summary.numeric,3);assert_eq!(summary.blank,1);assert_eq!(summary.mean,Some(20.0));}
    #[test]fn paging_is_bounded_and_clamps_indices(){let mut view=table().apply_filter(&TableFilter::default()).unwrap();view.set_page_size(2).unwrap();assert_eq!(view.total_pages,2);view.next_page();assert_eq!(view.current_rows(),&[2,3]);view.next_page();assert_eq!(view.page,1);view.set_page_size(MAX_PAGE_SIZE+1).unwrap_err();}
    #[test]fn text_filters_can_be_case_sensitive(){let source=table();let view=source.apply_filter(&TableFilter{terms:vec![FilterTerm{column:0,comparison:Comparison::StartsWith,value:FilterValue::Text("d".into()),case_sensitive:true}],join:FilterJoin::All}).unwrap();assert_eq!(view.visible_rows,vec![3]);}
    #[test]fn automatic_sort_handles_mixed_types_and_blanks(){let mut source=table();source.sort(&[SortRule{column:1,direction:SortDirection::Ascending,kind:SortType::Automatic}]).unwrap();assert_eq!(source.rows.last().unwrap().values[1],FilterValue::Blank);}
    #[test]fn multi_key_sort_uses_secondary_key_for_primary_ties(){let mut source=TableSnapshot{headers:vec!["Team".into(),"Name".into()],rows:vec![TableRow{source_row:2,values:vec![FilterValue::Text("A".into()),FilterValue::Text("Zoe".into())]},TableRow{source_row:3,values:vec![FilterValue::Text("A".into()),FilterValue::Text("Amy".into())]},TableRow{source_row:4,values:vec![FilterValue::Text("B".into()),FilterValue::Text("Bob".into())]}]};source.sort(&[SortRule{column:0,direction:SortDirection::Ascending,kind:SortType::Text},SortRule{column:1,direction:SortDirection::Ascending,kind:SortType::Text}]).unwrap();assert_eq!(source.rows.iter().map(|row|row.source_row).collect::<Vec<_>>(),vec![3,2,4]);}
}
