//! Bounded lookup primitives for spreadsheet formulas and data tools.
//! Uses borrowed slices, validates rectangular ranges and never builds a workbook-sized cache.
use std::cmp::Ordering;


pub const MAX_LOOKUP_CELLS: usize = 1_000_000;

pub const MAX_PATTERN_BYTES: usize = 4_096;

pub const MAX_WILDCARD_STEPS: usize = 2_000_000;


#[derive(Debug, Clone, PartialEq)]
pub enum Value<'a> { Blank, Number(f64), Text(&'a str), Boolean(bool) }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchMode { Exact, NextSmaller, NextLarger, Wildcard }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchMode { FirstToLast, LastToFirst, BinaryAscending, BinaryDescending }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LookupError { Empty, Shape, Index, NotFound, Unsorted, NonFinite, Limit, Pattern }

impl std::fmt::Display for LookupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Empty => "lookup range is empty", Self::Shape => "lookup range is not rectangular",
            Self::Index => "lookup index is outside the result range", Self::NotFound => "lookup value was not found",
            Self::Unsorted => "binary lookup requires sorted values", Self::NonFinite => "lookup number is not finite",
            Self::Limit => "lookup exceeds its resource limit", Self::Pattern => "wildcard pattern is invalid",
        })
    }
}
impl std::error::Error for LookupError {}

fn compare(a: &Value<'_>, b: &Value<'_>) -> Result<Ordering, LookupError> {
    use Value::*;

    Ok(match (a,b) {
        (Number(x),Number(y)) if x.is_finite() && y.is_finite() => x.total_cmp(y),
        (Number(_),Number(_)) => return Err(LookupError::NonFinite),
        (Text(x),Text(y)) => x.to_lowercase().cmp(&y.to_lowercase()),
        (Boolean(x),Boolean(y)) => x.cmp(y), (Blank,Blank) => Ordering::Equal,
        (Blank,_) => Ordering::Less, (_,Blank) => Ordering::Greater,
        (Number(_),_) => Ordering::Less, (_,Number(_)) => Ordering::Greater,
        (Boolean(_),Text(_)) => Ordering::Less, (Text(_),Boolean(_)) => Ordering::Greater,
    })
}
fn equal(a: &Value<'_>, b: &Value<'_>, sensitive: bool) -> Result<bool, LookupError> {
    use Value::*;

    Ok(match (a,b) {
        (Blank,Blank) => true,
        (Number(x),Number(y)) if x.is_finite() && y.is_finite() => x == y,
        (Number(_),Number(_)) => return Err(LookupError::NonFinite),
        (Text(x),Text(y)) if sensitive => x == y,
        (Text(x),Text(y)) => x.eq_ignore_ascii_case(y),
        (Boolean(x),Boolean(y)) => x == y, _ => false,
    })
}

/// Match a one-dimensional range. Binary modes verify monotonic ordering before searching.
pub fn find(needle: &Value<'_>, values: &[Value<'_>], mode: MatchMode, search: SearchMode, sensitive: bool) -> Result<usize, LookupError> {
    if values.is_empty() { return Err(LookupError::Empty);
 }
    if values.len() > MAX_LOOKUP_CELLS { return Err(LookupError::Limit);
 }
    if mode == MatchMode::Wildcard {
        let Value::Text(pattern) = needle else { return Err(LookupError::Pattern);
 };

        if pattern.len() > MAX_PATTERN_BYTES { return Err(LookupError::Limit);
 }
        let indices: Box<dyn Iterator<Item=usize>> = if search == SearchMode::LastToFirst { Box::new((0..values.len()).rev()) } else { Box::new(0..values.len()) };

        for i in indices { if let Value::Text(text) = values[i] { if wildcard(pattern,text,sensitive)? { return Ok(i);
 } } }
        return Err(LookupError::NotFound);

    }
    if matches!(search, SearchMode::FirstToLast | SearchMode::LastToFirst) {
        let indices: Box<dyn Iterator<Item=usize>> = if search == SearchMode::LastToFirst { Box::new((0..values.len()).rev()) } else { Box::new(0..values.len()) };

        let mut candidate = None;

        for i in indices {
            if equal(needle,&values[i],sensitive)? { return Ok(i);
 }
            if mode != MatchMode::Exact {
                let order = compare(&values[i],needle)?;

                if (mode == MatchMode::NextSmaller && order == Ordering::Less) { candidate=Some(i);
 } else if mode == MatchMode::NextLarger && order == Ordering::Greater && candidate.is_none() { candidate=Some(i);
 }
            }
        }
        return candidate.ok_or(LookupError::NotFound);

    }
    let ascending = search == SearchMode::BinaryAscending;

    for pair in values.windows(2) {
        let order=compare(&pair[0],&pair[1])?;

        if (ascending && order==Ordering::Greater)||(!ascending && order==Ordering::Less) { return Err(LookupError::Unsorted);
 }
    }
    let mut lo=0usize;
 let mut hi=values.len();

    while lo<hi {
        let mid=lo+(hi-lo)/2;

        let mut order=compare(&values[mid],needle)?;

        if !ascending { order=order.reverse();
 }
        if order==Ordering::Less { lo=mid+1;
 } else { hi=mid;
 }
    }
    if lo<values.len() && equal(needle,&values[lo],sensitive)? { return Ok(lo);
 }
    match (mode,ascending) {
        (MatchMode::NextLarger,true) if lo<values.len()=>Ok(lo),
        (MatchMode::NextSmaller,true) if lo>0=>Ok(lo-1),
        (MatchMode::NextSmaller,true) if lo==values.len()=>Ok(values.len()-1),
        (MatchMode::NextSmaller,false) if lo<values.len()=>Ok(lo),
        (MatchMode::NextLarger,false) if lo>0=>Ok(lo-1),
        _=>Err(LookupError::NotFound),
    }
}

/// XLOOKUP: the matching result is returned by reference;
 source ranges are not cloned.
pub fn xlookup<'a>(needle:&Value<'_>, keys:&[Value<'_>], results:&'a [Value<'a>], mode:MatchMode, search:SearchMode, sensitive:bool)->Result<&'a Value<'a>,LookupError>{
    if keys.len()!=results.len(){return Err(LookupError::Shape);
}
    let i=find(needle,keys,mode,search,sensitive)?;
 results.get(i).ok_or(LookupError::Index)
}

fn rectangular(table:&[Vec<Value<'_>>])->Result<(),LookupError>{
    let Some(first)=table.first() else{return Err(LookupError::Empty)};

    if first.is_empty()||table.iter().any(|r|r.len()!=first.len()){return Err(LookupError::Shape);
}
    if table.len().checked_mul(first.len()).filter(|n|*n<=MAX_LOOKUP_CELLS).is_none(){return Err(LookupError::Limit);
}
    Ok(())
}
pub fn vlookup<'a>(needle:&Value<'_>,table:&'a [Vec<Value<'a>>],column:usize,approximate:bool)->Result<&'a Value<'a>,LookupError>{
    rectangular(table)?;
 if column==0||column>table[0].len(){return Err(LookupError::Index);
}
    let keys:Vec<_>=table.iter().map(|r|r[0].clone()).collect();

    let mode=if approximate{MatchMode::NextSmaller}else{MatchMode::Exact};

    let row=find(needle,&keys,mode,SearchMode::FirstToLast,false)?;
 Ok(&table[row][column-1])
}
pub fn hlookup<'a>(needle:&Value<'_>,table:&'a [Vec<Value<'a>>],row:usize,approximate:bool)->Result<&'a Value<'a>,LookupError>{
    rectangular(table)?;
 if row==0||row>table.len(){return Err(LookupError::Index);
}
    let mode=if approximate{MatchMode::NextSmaller}else{MatchMode::Exact};

    let column=find(needle,&table[0],mode,SearchMode::FirstToLast,false)?;
 Ok(&table[row-1][column])
}

#[derive(Debug,Clone,PartialEq)]
pub enum IndexResult<'a>{Cell(&'a Value<'a>),Row(Vec<&'a Value<'a>>),Column(Vec<&'a Value<'a>>)}
pub fn index<'a>(table:&'a [Vec<Value<'a>>],row:usize,column:usize)->Result<IndexResult<'a>,LookupError>{
    rectangular(table)?;
 if row==0&&column==0{return Err(LookupError::Index);
}
    if row==0 {if column>table[0].len(){return Err(LookupError::Index);
} return Ok(IndexResult::Column(table.iter().map(|r|&r[column-1]).collect()));
}
    if column==0 {let r=table.get(row-1).ok_or(LookupError::Index)?;
return Ok(IndexResult::Row(r.iter().collect()));
}
    Ok(IndexResult::Cell(table.get(row-1).and_then(|r|r.get(column-1)).ok_or(LookupError::Index)?))
}

/// Bounded wildcard matcher with star, single-character and tilde-escape semantics.
pub fn wildcard(pattern:&str,text:&str,sensitive:bool)->Result<bool,LookupError>{
    if pattern.len()>MAX_PATTERN_BYTES||text.len()>MAX_PATTERN_BYTES*16{return Err(LookupError::Limit);
}
    let p:Vec<char>=pattern.chars().collect();
 let t:Vec<char>=text.chars().collect();

    if p.len().saturating_mul(t.len()+1)>MAX_WILDCARD_STEPS{return Err(LookupError::Limit);
}
    let mut prev=vec![false;
t.len()+1];
 prev[0]=true;
 let mut i=0;

    while i<p.len(){
        let mut token=p[i];
 let escaped=token=='~'&&i+1<p.len();
 if escaped{i+=1;
token=p[i];
}
        let mut next=vec![false;
t.len()+1];

        if token=='*'&&!escaped {next[0]=prev[0];
for j in 1..=t.len(){next[j]=prev[j]||next[j-1];
}}
        else if token=='?'&&!escaped {for j in 1..=t.len(){next[j]=prev[j-1];
}}
        else {for j in 1..=t.len(){let a=token;
let b=t[j-1];
let same=if sensitive{a==b}else{a.to_lowercase().to_string()==b.to_lowercase().to_string()};
next[j]=prev[j-1]&&same;
}}
        prev=next;
i+=1;

    }
    Ok(prev[t.len()])
}

#[cfg(test)]
mod tests{
 use super::*;

 fn texts<'a>(s:&'a [&'a str])->Vec<Value<'a>>{s.iter().map(|x|Value::Text(x)).collect()}
 #[test]fn exact_and_reverse_duplicate(){let v=texts(&["A","B","A"]);
assert_eq!(find(&Value::Text("a"),&v,MatchMode::Exact,SearchMode::LastToFirst,false),Ok(2));
}
 #[test]fn next_larger_selects_nearest_forward_candidate(){let v=vec![Value::Number(1.0),Value::Number(5.0),Value::Number(9.0)];
assert_eq!(find(&Value::Number(4.0),&v,MatchMode::NextLarger,SearchMode::FirstToLast,false),Ok(1));
}
 #[test]fn binary_modes_validate_order(){let v=vec![Value::Number(1.0),Value::Number(4.0),Value::Number(9.0)];
assert_eq!(find(&Value::Number(5.0),&v,MatchMode::NextSmaller,SearchMode::BinaryAscending,false),Ok(1));
let bad=vec![Value::Number(4.0),Value::Number(1.0)];
assert_eq!(find(&Value::Number(2.0),&bad,MatchMode::Exact,SearchMode::BinaryAscending,false),Err(LookupError::Unsorted));
}
 #[test]fn xlookup_returns_borrowed_result(){let k=texts(&["id","name"]);
let v=texts(&["7","Ada"]);
assert_eq!(xlookup(&Value::Text("name"),&k,&v,MatchMode::Exact,SearchMode::FirstToLast,false),Ok(&v[1]));
}
 #[test]fn v_and_h_lookup(){let t=vec![texts(&["ID","Name"]),texts(&["1","Ada"]),texts(&["2","Linus"])];
assert_eq!(vlookup(&Value::Text("2"),&t,2,false),Ok(&t[2][1]));
assert_eq!(hlookup(&Value::Text("Name"),&t,2,false),Ok(&t[1][1]));
}
 #[test]fn index_returns_cell_row_or_column(){let t=vec![vec![Value::Number(1.0),Value::Number(2.0)],vec![Value::Number(3.0),Value::Number(4.0)]];
assert!(matches!(index(&t,2,1),Ok(IndexResult::Cell(_))));
assert!(matches!(index(&t,0,2),Ok(IndexResult::Column(v))if v.len()==2));
assert!(matches!(index(&t,1,0),Ok(IndexResult::Row(v))if v.len()==2));
}
 #[test]fn wildcard_star_question_and_escape(){assert!(wildcard("Stru*Office","StrudelOffice",false).unwrap());
assert!(wildcard("A?C","ABC",true).unwrap());
assert!(wildcard("~*","*",true).unwrap());
assert!(!wildcard("A?C","AC",true).unwrap());
}
 #[test]fn rejects_ragged_ranges_and_bad_indices(){let t=vec![texts(&["A"]),texts(&["B","C"])];
assert_eq!(vlookup(&Value::Text("A"),&t,1,false),Err(LookupError::Shape));
}
}
