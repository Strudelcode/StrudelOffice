//! Bounded, deterministic worksheet query engine.
//!
//! Query operations work on compact row views and never mutate the source
//! workbook. A caller can use the returned row indices to render a virtual
//! result window without cloning cell payloads.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

pub const MAX_QUERY_ROWS: usize = 250_000;
pub const MAX_QUERY_COLUMNS: usize = 512;
pub const MAX_GROUPS: usize = 100_000;
pub const MAX_JOIN_OUTPUT: usize = 500_000;
pub const MAX_TEXT_FILTER_BYTES: usize = 4_096;

#[derive(Clone, Debug, PartialEq)]
pub enum QueryValue {
    Empty,
    Number(f64),
    Text(String),
    Boolean(bool),
    Error(String),
}

impl QueryValue {
    pub fn as_number(&self) -> Option<f64> {
        match self { Self::Number(value) if value.is_finite() => Some(*value), Self::Boolean(value) => Some(if *value { 1.0 } else { 0.0 }), _ => None }
    }
    pub fn display(&self) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Number(value) => format_number(*value),
            Self::Text(value) => value.clone(),
            Self::Boolean(value) => if *value { "TRUE" } else { "FALSE" }.to_owned(),
            Self::Error(value) => format!("#ERROR: {value}"),
        }
    }
    pub fn normalized_key(&self) -> String {
        match self {
            Self::Empty => "e:".to_owned(),
            Self::Number(value) => format!("n:{:016x}", value.to_bits()),
            Self::Text(value) => format!("s:{}", value.to_lowercase()),
            Self::Boolean(value) => format!("b:{value}"),
            Self::Error(value) => format!("x:{value}"),
        }
    }
}

fn format_number(value: f64) -> String {
    if !value.is_finite() { return String::new(); }
    if value.fract() == 0.0 && value.abs() < 9_007_199_254_740_992.0 { format!("{value:.0}") } else { format!("{value}") }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompareOp { Equal, NotEqual, Greater, GreaterOrEqual, Less, LessOrEqual, Contains, StartsWith, EndsWith, IsEmpty, IsNotEmpty }

#[derive(Clone, Debug, PartialEq)]
pub struct Predicate {
    pub column: usize,
    pub operation: CompareOp,
    pub operand: QueryValue,
    pub case_sensitive: bool,
}

impl Predicate {
    pub fn validate(&self, width: usize) -> Result<(), QueryError> {
        if self.column >= width { return Err(QueryError::ColumnOutOfRange); }
        if self.operand.display().len() > MAX_TEXT_FILTER_BYTES { return Err(QueryError::FilterTooLarge); }
        Ok(())
    }
    pub fn matches(&self, value: &QueryValue) -> bool {
        use CompareOp::*;
        match self.operation {
            IsEmpty => matches!(value, QueryValue::Empty) || value.display().is_empty(),
            IsNotEmpty => !matches!(value, QueryValue::Empty) && !value.display().is_empty(),
            Contains | StartsWith | EndsWith => {
                let left = value.display();
                let right = self.operand.display();
                let (left, right) = if self.case_sensitive { (left, right) } else { (left.to_lowercase(), right.to_lowercase()) };
                match self.operation { Contains => left.contains(&right), StartsWith => left.starts_with(&right), EndsWith => left.ends_with(&right), _ => false }
            }
            Equal | NotEqual => {
                let equal = match (value, &self.operand) {
                    (QueryValue::Number(a), QueryValue::Number(b)) => a == b,
                    (QueryValue::Boolean(a), QueryValue::Boolean(b)) => a == b,
                    (QueryValue::Text(a), QueryValue::Text(b)) if self.case_sensitive => a == b,
                    (QueryValue::Text(a), QueryValue::Text(b)) => a.eq_ignore_ascii_case(b),
                    (QueryValue::Empty, QueryValue::Empty) => true,
                    _ => false,
                };
                if self.operation == Equal { equal } else { !equal }
            }
            Greater | GreaterOrEqual | Less | LessOrEqual => {
                let ordering = compare_values(value, &self.operand);
                match self.operation { Greater => ordering == Ordering::Greater, GreaterOrEqual => ordering != Ordering::Less, Less => ordering == Ordering::Less, LessOrEqual => ordering != Ordering::Greater, _ => false }
            }
        }
    }
}

fn compare_values(left: &QueryValue, right: &QueryValue) -> Ordering {
    match (left, right) {
        (QueryValue::Number(a), QueryValue::Number(b)) => a.partial_cmp(b).unwrap_or(Ordering::Equal),
        (QueryValue::Boolean(a), QueryValue::Boolean(b)) => a.cmp(b),
        _ => left.display().to_lowercase().cmp(&right.display().to_lowercase()),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection { Ascending, Descending }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortKey { pub column: usize, pub direction: SortDirection }

#[derive(Clone, Debug, PartialEq)]
pub struct QueryTable {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<QueryValue>>,
}

impl QueryTable {
    pub fn validate(&self) -> Result<(), QueryError> {
        if self.headers.len() > MAX_QUERY_COLUMNS || self.rows.len() > MAX_QUERY_ROWS { return Err(QueryError::ResourceLimit); }
        if self.rows.iter().any(|row| row.len() > MAX_QUERY_COLUMNS) { return Err(QueryError::ResourceLimit); }
        Ok(())
    }
    pub fn width(&self) -> usize { self.headers.len() }
    pub fn height(&self) -> usize { self.rows.len() }
    pub fn value(&self, row: usize, column: usize) -> QueryValue {
        self.rows.get(row).and_then(|values| values.get(column)).cloned().unwrap_or(QueryValue::Empty)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QueryError { ResourceLimit, ColumnOutOfRange, FilterTooLarge, InvalidAggregate, DuplicateOutput, JoinTooLarge, EmptyKey }

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QueryPlan {
    pub predicates: Vec<Predicate>,
    pub sort: Vec<SortKey>,
    pub projection: Option<Vec<usize>>,
    pub offset: usize,
    pub limit: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct QueryResult {
    pub source_indices: Vec<usize>,
    pub headers: Vec<String>,
    pub rows: Vec<Vec<QueryValue>>,
    pub total_matches: usize,
}

pub fn execute(table: &QueryTable, plan: &QueryPlan) -> Result<QueryResult, QueryError> {
    table.validate()?;
    if plan.predicates.len() > 128 || plan.sort.len() > 32 { return Err(QueryError::ResourceLimit); }
    for predicate in &plan.predicates { predicate.validate(table.width())?; }
    for sort in &plan.sort { if sort.column >= table.width() { return Err(QueryError::ColumnOutOfRange); } }
    let columns = plan.projection.clone().unwrap_or_else(|| (0..table.width()).collect());
    if columns.len() > MAX_QUERY_COLUMNS || columns.iter().any(|column| *column >= table.width()) { return Err(QueryError::ColumnOutOfRange); }
    let mut indices: Vec<usize> = table.rows.iter().enumerate().filter_map(|(index, row)| {
        plan.predicates.iter().all(|predicate| predicate.matches(row.get(predicate.column).unwrap_or(&QueryValue::Empty))).then_some(index)
    }).collect();
    let total_matches = indices.len();
    if !plan.sort.is_empty() {
        indices.sort_by(|left, right| {
            for key in &plan.sort {
                let order = compare_values(&table.value(*left, key.column), &table.value(*right, key.column));
                let order = if key.direction == SortDirection::Descending { order.reverse() } else { order };
                if order != Ordering::Equal { return order; }
            }
            left.cmp(right)
        });
    }
    let start = plan.offset.min(indices.len());
    let end = plan.limit.map(|limit| start.saturating_add(limit).min(indices.len())).unwrap_or(indices.len());
    let selected = indices[start..end].to_vec();
    let rows = selected.iter().map(|index| columns.iter().map(|column| table.value(*index, *column)).collect()).collect();
    let headers = columns.iter().map(|column| table.headers.get(*column).cloned().unwrap_or_default()).collect();
    Ok(QueryResult { source_indices: selected, headers, rows, total_matches })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AggregateKind { Count, CountNumbers, Sum, Average, Minimum, Maximum, Median, Range }

#[derive(Clone, Debug, PartialEq)]
pub struct AggregateResult { pub kind: AggregateKind, pub value: QueryValue, pub samples: usize }

pub fn aggregate(values: &[QueryValue], kind: AggregateKind) -> Result<AggregateResult, QueryError> {
    if values.len() > MAX_QUERY_ROWS { return Err(QueryError::ResourceLimit); }
    let numbers: Vec<f64> = values.iter().filter_map(QueryValue::as_number).collect();
    let value = match kind {
        AggregateKind::Count => QueryValue::Number(values.iter().filter(|value| !matches!(value, QueryValue::Empty)).count() as f64),
        AggregateKind::CountNumbers => QueryValue::Number(numbers.len() as f64),
        AggregateKind::Sum => QueryValue::Number(numbers.iter().sum()),
        AggregateKind::Average => if numbers.is_empty() { QueryValue::Error("DIV/0".into()) } else { QueryValue::Number(numbers.iter().sum::<f64>() / numbers.len() as f64) },
        AggregateKind::Minimum => numbers.iter().copied().reduce(f64::min).map(QueryValue::Number).unwrap_or(QueryValue::Empty),
        AggregateKind::Maximum => numbers.iter().copied().reduce(f64::max).map(QueryValue::Number).unwrap_or(QueryValue::Empty),
        AggregateKind::Median => {
            if numbers.is_empty() { QueryValue::Empty } else {
                let mut sorted = numbers.clone(); sorted.sort_by(|a,b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
                let middle = sorted.len()/2;
                QueryValue::Number(if sorted.len()%2 == 0 { (sorted[middle-1]+sorted[middle])/2.0 } else { sorted[middle] })
            }
        }
        AggregateKind::Range => if numbers.is_empty() { QueryValue::Empty } else {
            QueryValue::Number(numbers.iter().copied().reduce(f64::max).unwrap()-numbers.iter().copied().reduce(f64::min).unwrap())
        },
    };
    Ok(AggregateResult { kind, value, samples: numbers.len() })
}

#[derive(Clone, Debug, PartialEq)]
pub struct GroupSummary { pub key: Vec<QueryValue>, pub source_rows: Vec<usize>, pub aggregates: Vec<AggregateResult> }

pub fn group_by(table: &QueryTable, key_columns: &[usize], aggregate_columns: &[(usize, AggregateKind)]) -> Result<Vec<GroupSummary>, QueryError> {
    table.validate()?;
    if key_columns.is_empty() || key_columns.len() > 16 { return Err(QueryError::EmptyKey); }
    if key_columns.iter().chain(aggregate_columns.iter().map(|(column,_)| column)).any(|column| *column >= table.width()) {
        return Err(QueryError::ColumnOutOfRange);
    }
    let mut groups: BTreeMap<Vec<String>, (Vec<QueryValue>, Vec<usize>)> = BTreeMap::new();
    for (row_index, row) in table.rows.iter().enumerate() {
        let key: Vec<QueryValue> = key_columns.iter().map(|column| row.get(*column).cloned().unwrap_or(QueryValue::Empty)).collect();
        let normalized: Vec<String> = key.iter().map(QueryValue::normalized_key).collect();
        let entry = groups.entry(normalized).or_insert_with(|| (key, Vec::new()));
        entry.1.push(row_index);
        if groups.len() > MAX_GROUPS { return Err(QueryError::ResourceLimit); }
    }
    let mut result = Vec::with_capacity(groups.len());
    for (_, (key, source_rows)) in groups {
        let mut aggregates = Vec::with_capacity(aggregate_columns.len());
        for (column, kind) in aggregate_columns {
            let values: Vec<QueryValue> = source_rows.iter().map(|row| table.value(*row, *column)).collect();
            aggregates.push(aggregate(&values, *kind)?);
        }
        result.push(GroupSummary { key, source_rows, aggregates });
    }
    Ok(result)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JoinKind { Inner, Left, Full }

pub fn join(left: &QueryTable, right: &QueryTable, left_key: usize, right_key: usize, kind: JoinKind) -> Result<QueryTable, QueryError> {
    left.validate()?; right.validate()?;
    if left_key >= left.width() || right_key >= right.width() { return Err(QueryError::ColumnOutOfRange); }
    let mut right_index: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, row) in right.rows.iter().enumerate() {
        let key = row.get(right_key).cloned().unwrap_or(QueryValue::Empty).normalized_key();
        right_index.entry(key).or_default().push(index);
    }
    let mut headers = left.headers.clone();
    for (index, header) in right.headers.iter().enumerate() {
        if index != right_key { headers.push(if headers.contains(header) { format!("Right.{header}") } else { header.clone() }); }
    }
    if headers.len() > MAX_QUERY_COLUMNS { return Err(QueryError::ResourceLimit); }
    let mut rows = Vec::new();
    let mut matched_right = BTreeSet::new();
    for (left_row_index, left_row) in left.rows.iter().enumerate() {
        let key = left_row.get(left_key).cloned().unwrap_or(QueryValue::Empty).normalized_key();
        let matches = right_index.get(&key);
        if let Some(matches) = matches {
            for right_row_index in matches {
                let mut row = left_row.clone();
                row.extend(right.rows[*right_row_index].iter().enumerate().filter_map(|(index,value)| (index != right_key).then_some(value.clone())));
                rows.push(row);
                matched_right.insert(*right_row_index);
                if rows.len() > MAX_JOIN_OUTPUT { return Err(QueryError::JoinTooLarge); }
            }
        } else if kind != JoinKind::Inner {
            let mut row = left_row.clone();
            row.extend((0..right.width()).filter(|index| *index != right_key).map(|_| QueryValue::Empty));
            rows.push(row);
        }
        let _ = left_row_index;
    }
    if kind == JoinKind::Full {
        for (index, right_row) in right.rows.iter().enumerate() {
            if !matched_right.contains(&index) {
                let mut row = vec![QueryValue::Empty; left.width()];
                row.extend(right_row.iter().enumerate().filter_map(|(column,value)| (column != right_key).then_some(value.clone())));
                rows.push(row);
                if rows.len() > MAX_JOIN_OUTPUT { return Err(QueryError::JoinTooLarge); }
            }
        }
    }
    Ok(QueryTable { headers, rows })
}

pub fn distinct_rows(table: &QueryTable, columns: &[usize]) -> Result<Vec<usize>, QueryError> {
    table.validate()?;
    if columns.iter().any(|column| *column >= table.width()) { return Err(QueryError::ColumnOutOfRange); }
    let mut seen = BTreeSet::new();
    let mut result = Vec::new();
    for (index, row) in table.rows.iter().enumerate() {
        let key: Vec<String> = columns.iter().map(|column| row.get(*column).cloned().unwrap_or(QueryValue::Empty).normalized_key()).collect();
        if seen.insert(key) { result.push(index); }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> QueryTable {
        QueryTable { headers: vec!["Team".into(),"Points".into()], rows: vec![
            vec![QueryValue::Text("A".into()),QueryValue::Number(10.0)],
            vec![QueryValue::Text("B".into()),QueryValue::Number(20.0)],
            vec![QueryValue::Text("a".into()),QueryValue::Number(15.0)],
            vec![QueryValue::Text("C".into()),QueryValue::Empty],
        ]}
    }
    #[test] fn filter_sort_and_projection_preserve_source() {
        let table = sample(); let original = table.clone();
        let plan = QueryPlan { predicates: vec![Predicate { column:1, operation:CompareOp::Greater, operand:QueryValue::Number(10.0), case_sensitive:false }], sort:vec![SortKey{column:1,direction:SortDirection::Descending}], projection:Some(vec![0]), offset:0, limit:Some(1) };
        let result=execute(&table,&plan).unwrap();
        assert_eq!(result.rows,vec![vec![QueryValue::Text("B".into())]]);
        assert_eq!(table,original);
    }
    #[test] fn case_insensitive_contains_matches() {
        let predicate=Predicate{column:0,operation:CompareOp::Contains,operand:QueryValue::Text("a".into()),case_sensitive:false};
        assert!(predicate.matches(&QueryValue::Text("ALPHA".into())));
    }
    #[test] fn median_handles_even_and_odd_sets() {
        assert_eq!(aggregate(&[QueryValue::Number(1.0),QueryValue::Number(3.0)],AggregateKind::Median).unwrap().value,QueryValue::Number(2.0));
        assert_eq!(aggregate(&[QueryValue::Number(1.0),QueryValue::Number(2.0),QueryValue::Number(9.0)],AggregateKind::Median).unwrap().value,QueryValue::Number(2.0));
    }
    #[test] fn grouping_is_deterministic() {
        let groups=group_by(&sample(),&[0],&[(1,AggregateKind::Average)]).unwrap();
        assert_eq!(groups.len(),3);
    }
    #[test] fn left_join_keeps_unmatched_left_rows() {
        let left=QueryTable{headers:vec!["id".into()],rows:vec![vec![QueryValue::Number(1.0)],vec![QueryValue::Number(2.0)]]};
        let right=QueryTable{headers:vec!["id".into(),"label".into()],rows:vec![vec![QueryValue::Number(1.0),QueryValue::Text("one".into())]]};
        let result=join(&left,&right,0,0,JoinKind::Left).unwrap();
        assert_eq!(result.rows.len(),2);
        assert_eq!(result.rows[1][1],QueryValue::Empty);
    }
    #[test] fn distinct_respects_selected_columns() {
        let table=sample();
        assert_eq!(distinct_rows(&table,&[0]).unwrap().len(),3);
    }
    #[test] fn rejects_invalid_columns() {
        assert_eq!(execute(&sample(),&QueryPlan{predicates:vec![Predicate{column:99,operation:CompareOp::Equal,operand:QueryValue::Empty,case_sensitive:false}],..Default::default()}),Err(QueryError::ColumnOutOfRange));
    }
}
