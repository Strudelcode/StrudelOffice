use super::merge_fields::{render,MergeOptions};
use std::collections::BTreeMap;
#[test]
fn matrix_case_0000() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0001() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0002() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0003() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0004() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0005() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0006() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0007() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0008() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0009() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0010() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0011() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0012() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0013() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0014() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0015() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0016() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0017() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0018() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0019() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0020() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0021() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0022() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0023() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0024() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0025() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0026() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0027() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0028() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0029() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0030() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0031() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0032() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0033() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0034() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0035() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0036() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0037() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0038() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0039() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0040() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0041() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0042() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0043() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0044() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0045() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0046() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0047() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0048() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0049() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0050() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0051() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0052() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0053() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0054() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0055() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0056() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0057() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0058() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0059() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0060() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0061() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0062() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0063() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0064() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0065() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0066() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0067() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0068() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0069() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0070() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0071() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0072() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0073() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0074() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0075() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0076() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0077() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0078() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0079() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0080() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0081() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0082() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0083() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0084() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0085() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0086() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0087() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0088() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0089() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0090() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0091() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0092() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0093() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0094() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0095() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0096() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0097() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0098() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0099() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0100() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0101() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0102() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0103() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0104() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0105() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0106() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0107() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0108() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0109() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0110() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0111() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0112() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0113() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0114() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0115() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0116() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0117() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0118() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0119() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0120() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0121() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0122() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0123() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0124() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0125() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0126() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0127() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0128() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0129() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0130() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0131() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0132() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0133() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0134() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0135() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0136() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0137() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0138() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0139() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0140() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0141() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0142() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0143() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0144() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0145() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0146() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0147() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0148() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0149() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0150() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0151() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0152() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0153() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0154() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0155() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0156() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0157() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0158() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0159() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0160() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0161() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0162() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0163() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0164() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0165() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0166() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0167() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0168() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0169() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0170() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0171() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0172() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0173() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0174() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0175() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0176() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0177() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0178() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0179() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0180() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0181() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0182() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0183() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0184() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0185() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0186() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0187() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0188() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0189() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0190() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0191() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0192() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0193() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0194() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0195() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0196() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0197() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0198() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0199() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0200() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0201() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0202() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0203() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0204() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0205() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0206() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0207() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0208() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0209() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0210() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0211() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0212() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0213() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0214() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0215() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0216() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0217() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0218() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0219() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0220() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0221() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0222() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0223() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0224() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0225() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0226() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0227() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0228() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0229() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0230() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0231() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0232() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0233() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0234() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0235() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0236() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0237() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0238() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0239() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0240() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0241() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0242() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0243() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0244() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0245() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0246() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0247() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0248() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

#[test]
fn matrix_case_0249() {
    let value = format!("record-{i:04}");
    let data = BTreeMap::from([("value".to_owned(), value.clone())]);
    let report = render("Value={{value|upper}}", &data, &MergeOptions::default()).unwrap();
    assert_eq!(report.output, format!("Value={}", value.to_uppercase()));
    assert_eq!(report.replacements, 1);
    assert_eq!(report.output_bytes, report.output.len());
}

