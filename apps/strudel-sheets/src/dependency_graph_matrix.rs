use super::dependency_graph::{CellRef,DependencyGraph};
#[test]
fn matrix_case_0000() {
    let a = CellRef::new(0, 0, 0);
    let b = CellRef::new(0, 1, 0);
    let c = CellRef::new(0, 2, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0001() {
    let a = CellRef::new(1, 1, 0);
    let b = CellRef::new(1, 2, 0);
    let c = CellRef::new(1, 3, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0002() {
    let a = CellRef::new(2, 2, 0);
    let b = CellRef::new(2, 3, 0);
    let c = CellRef::new(2, 4, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0003() {
    let a = CellRef::new(3, 3, 0);
    let b = CellRef::new(3, 4, 0);
    let c = CellRef::new(3, 5, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0004() {
    let a = CellRef::new(4, 4, 0);
    let b = CellRef::new(4, 5, 0);
    let c = CellRef::new(4, 6, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0005() {
    let a = CellRef::new(5, 5, 0);
    let b = CellRef::new(5, 6, 0);
    let c = CellRef::new(5, 7, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0006() {
    let a = CellRef::new(6, 6, 0);
    let b = CellRef::new(6, 7, 0);
    let c = CellRef::new(6, 8, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0007() {
    let a = CellRef::new(0, 7, 0);
    let b = CellRef::new(0, 8, 0);
    let c = CellRef::new(0, 9, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0008() {
    let a = CellRef::new(1, 8, 0);
    let b = CellRef::new(1, 9, 0);
    let c = CellRef::new(1, 10, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0009() {
    let a = CellRef::new(2, 9, 0);
    let b = CellRef::new(2, 10, 0);
    let c = CellRef::new(2, 11, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0010() {
    let a = CellRef::new(3, 10, 0);
    let b = CellRef::new(3, 11, 0);
    let c = CellRef::new(3, 12, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0011() {
    let a = CellRef::new(4, 11, 0);
    let b = CellRef::new(4, 12, 0);
    let c = CellRef::new(4, 13, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0012() {
    let a = CellRef::new(5, 12, 0);
    let b = CellRef::new(5, 13, 0);
    let c = CellRef::new(5, 14, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0013() {
    let a = CellRef::new(6, 13, 0);
    let b = CellRef::new(6, 14, 0);
    let c = CellRef::new(6, 15, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0014() {
    let a = CellRef::new(0, 14, 0);
    let b = CellRef::new(0, 15, 0);
    let c = CellRef::new(0, 16, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0015() {
    let a = CellRef::new(1, 15, 0);
    let b = CellRef::new(1, 16, 0);
    let c = CellRef::new(1, 17, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0016() {
    let a = CellRef::new(2, 16, 0);
    let b = CellRef::new(2, 17, 0);
    let c = CellRef::new(2, 18, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0017() {
    let a = CellRef::new(3, 17, 0);
    let b = CellRef::new(3, 18, 0);
    let c = CellRef::new(3, 19, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0018() {
    let a = CellRef::new(4, 18, 0);
    let b = CellRef::new(4, 19, 0);
    let c = CellRef::new(4, 20, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0019() {
    let a = CellRef::new(5, 19, 0);
    let b = CellRef::new(5, 20, 0);
    let c = CellRef::new(5, 21, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0020() {
    let a = CellRef::new(6, 20, 0);
    let b = CellRef::new(6, 21, 0);
    let c = CellRef::new(6, 22, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0021() {
    let a = CellRef::new(0, 21, 0);
    let b = CellRef::new(0, 22, 0);
    let c = CellRef::new(0, 23, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0022() {
    let a = CellRef::new(1, 22, 0);
    let b = CellRef::new(1, 23, 0);
    let c = CellRef::new(1, 24, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0023() {
    let a = CellRef::new(2, 23, 0);
    let b = CellRef::new(2, 24, 0);
    let c = CellRef::new(2, 25, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0024() {
    let a = CellRef::new(3, 24, 0);
    let b = CellRef::new(3, 25, 0);
    let c = CellRef::new(3, 26, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0025() {
    let a = CellRef::new(4, 25, 0);
    let b = CellRef::new(4, 26, 0);
    let c = CellRef::new(4, 27, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0026() {
    let a = CellRef::new(5, 26, 0);
    let b = CellRef::new(5, 27, 0);
    let c = CellRef::new(5, 28, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0027() {
    let a = CellRef::new(6, 27, 0);
    let b = CellRef::new(6, 28, 0);
    let c = CellRef::new(6, 29, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0028() {
    let a = CellRef::new(0, 28, 0);
    let b = CellRef::new(0, 29, 0);
    let c = CellRef::new(0, 30, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0029() {
    let a = CellRef::new(1, 29, 0);
    let b = CellRef::new(1, 30, 0);
    let c = CellRef::new(1, 31, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0030() {
    let a = CellRef::new(2, 30, 0);
    let b = CellRef::new(2, 31, 0);
    let c = CellRef::new(2, 32, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0031() {
    let a = CellRef::new(3, 31, 0);
    let b = CellRef::new(3, 32, 0);
    let c = CellRef::new(3, 33, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0032() {
    let a = CellRef::new(4, 32, 0);
    let b = CellRef::new(4, 33, 0);
    let c = CellRef::new(4, 34, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0033() {
    let a = CellRef::new(5, 33, 0);
    let b = CellRef::new(5, 34, 0);
    let c = CellRef::new(5, 35, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0034() {
    let a = CellRef::new(6, 34, 0);
    let b = CellRef::new(6, 35, 0);
    let c = CellRef::new(6, 36, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0035() {
    let a = CellRef::new(0, 35, 0);
    let b = CellRef::new(0, 36, 0);
    let c = CellRef::new(0, 37, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0036() {
    let a = CellRef::new(1, 36, 0);
    let b = CellRef::new(1, 37, 0);
    let c = CellRef::new(1, 38, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0037() {
    let a = CellRef::new(2, 37, 0);
    let b = CellRef::new(2, 38, 0);
    let c = CellRef::new(2, 39, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0038() {
    let a = CellRef::new(3, 38, 0);
    let b = CellRef::new(3, 39, 0);
    let c = CellRef::new(3, 40, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0039() {
    let a = CellRef::new(4, 39, 0);
    let b = CellRef::new(4, 40, 0);
    let c = CellRef::new(4, 41, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0040() {
    let a = CellRef::new(5, 40, 0);
    let b = CellRef::new(5, 41, 0);
    let c = CellRef::new(5, 42, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0041() {
    let a = CellRef::new(6, 41, 0);
    let b = CellRef::new(6, 42, 0);
    let c = CellRef::new(6, 43, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0042() {
    let a = CellRef::new(0, 42, 0);
    let b = CellRef::new(0, 43, 0);
    let c = CellRef::new(0, 44, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0043() {
    let a = CellRef::new(1, 43, 0);
    let b = CellRef::new(1, 44, 0);
    let c = CellRef::new(1, 45, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0044() {
    let a = CellRef::new(2, 44, 0);
    let b = CellRef::new(2, 45, 0);
    let c = CellRef::new(2, 46, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0045() {
    let a = CellRef::new(3, 45, 0);
    let b = CellRef::new(3, 46, 0);
    let c = CellRef::new(3, 47, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0046() {
    let a = CellRef::new(4, 46, 0);
    let b = CellRef::new(4, 47, 0);
    let c = CellRef::new(4, 48, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0047() {
    let a = CellRef::new(5, 47, 0);
    let b = CellRef::new(5, 48, 0);
    let c = CellRef::new(5, 49, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0048() {
    let a = CellRef::new(6, 48, 0);
    let b = CellRef::new(6, 49, 0);
    let c = CellRef::new(6, 50, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0049() {
    let a = CellRef::new(0, 49, 0);
    let b = CellRef::new(0, 50, 0);
    let c = CellRef::new(0, 51, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0050() {
    let a = CellRef::new(1, 50, 0);
    let b = CellRef::new(1, 51, 0);
    let c = CellRef::new(1, 52, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0051() {
    let a = CellRef::new(2, 51, 0);
    let b = CellRef::new(2, 52, 0);
    let c = CellRef::new(2, 53, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0052() {
    let a = CellRef::new(3, 52, 0);
    let b = CellRef::new(3, 53, 0);
    let c = CellRef::new(3, 54, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0053() {
    let a = CellRef::new(4, 53, 0);
    let b = CellRef::new(4, 54, 0);
    let c = CellRef::new(4, 55, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0054() {
    let a = CellRef::new(5, 54, 0);
    let b = CellRef::new(5, 55, 0);
    let c = CellRef::new(5, 56, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0055() {
    let a = CellRef::new(6, 55, 0);
    let b = CellRef::new(6, 56, 0);
    let c = CellRef::new(6, 57, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0056() {
    let a = CellRef::new(0, 56, 0);
    let b = CellRef::new(0, 57, 0);
    let c = CellRef::new(0, 58, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0057() {
    let a = CellRef::new(1, 57, 0);
    let b = CellRef::new(1, 58, 0);
    let c = CellRef::new(1, 59, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0058() {
    let a = CellRef::new(2, 58, 0);
    let b = CellRef::new(2, 59, 0);
    let c = CellRef::new(2, 60, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0059() {
    let a = CellRef::new(3, 59, 0);
    let b = CellRef::new(3, 60, 0);
    let c = CellRef::new(3, 61, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0060() {
    let a = CellRef::new(4, 60, 0);
    let b = CellRef::new(4, 61, 0);
    let c = CellRef::new(4, 62, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0061() {
    let a = CellRef::new(5, 61, 0);
    let b = CellRef::new(5, 62, 0);
    let c = CellRef::new(5, 63, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0062() {
    let a = CellRef::new(6, 62, 0);
    let b = CellRef::new(6, 63, 0);
    let c = CellRef::new(6, 64, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0063() {
    let a = CellRef::new(0, 63, 0);
    let b = CellRef::new(0, 64, 0);
    let c = CellRef::new(0, 65, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0064() {
    let a = CellRef::new(1, 64, 0);
    let b = CellRef::new(1, 65, 0);
    let c = CellRef::new(1, 66, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0065() {
    let a = CellRef::new(2, 65, 0);
    let b = CellRef::new(2, 66, 0);
    let c = CellRef::new(2, 67, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0066() {
    let a = CellRef::new(3, 66, 0);
    let b = CellRef::new(3, 67, 0);
    let c = CellRef::new(3, 68, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0067() {
    let a = CellRef::new(4, 67, 0);
    let b = CellRef::new(4, 68, 0);
    let c = CellRef::new(4, 69, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0068() {
    let a = CellRef::new(5, 68, 0);
    let b = CellRef::new(5, 69, 0);
    let c = CellRef::new(5, 70, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0069() {
    let a = CellRef::new(6, 69, 0);
    let b = CellRef::new(6, 70, 0);
    let c = CellRef::new(6, 71, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0070() {
    let a = CellRef::new(0, 70, 0);
    let b = CellRef::new(0, 71, 0);
    let c = CellRef::new(0, 72, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0071() {
    let a = CellRef::new(1, 71, 0);
    let b = CellRef::new(1, 72, 0);
    let c = CellRef::new(1, 73, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0072() {
    let a = CellRef::new(2, 72, 0);
    let b = CellRef::new(2, 73, 0);
    let c = CellRef::new(2, 74, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0073() {
    let a = CellRef::new(3, 73, 0);
    let b = CellRef::new(3, 74, 0);
    let c = CellRef::new(3, 75, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0074() {
    let a = CellRef::new(4, 74, 0);
    let b = CellRef::new(4, 75, 0);
    let c = CellRef::new(4, 76, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0075() {
    let a = CellRef::new(5, 75, 0);
    let b = CellRef::new(5, 76, 0);
    let c = CellRef::new(5, 77, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0076() {
    let a = CellRef::new(6, 76, 0);
    let b = CellRef::new(6, 77, 0);
    let c = CellRef::new(6, 78, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0077() {
    let a = CellRef::new(0, 77, 0);
    let b = CellRef::new(0, 78, 0);
    let c = CellRef::new(0, 79, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0078() {
    let a = CellRef::new(1, 78, 0);
    let b = CellRef::new(1, 79, 0);
    let c = CellRef::new(1, 80, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0079() {
    let a = CellRef::new(2, 79, 0);
    let b = CellRef::new(2, 80, 0);
    let c = CellRef::new(2, 81, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0080() {
    let a = CellRef::new(3, 80, 0);
    let b = CellRef::new(3, 81, 0);
    let c = CellRef::new(3, 82, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0081() {
    let a = CellRef::new(4, 81, 0);
    let b = CellRef::new(4, 82, 0);
    let c = CellRef::new(4, 83, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0082() {
    let a = CellRef::new(5, 82, 0);
    let b = CellRef::new(5, 83, 0);
    let c = CellRef::new(5, 84, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0083() {
    let a = CellRef::new(6, 83, 0);
    let b = CellRef::new(6, 84, 0);
    let c = CellRef::new(6, 85, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0084() {
    let a = CellRef::new(0, 84, 0);
    let b = CellRef::new(0, 85, 0);
    let c = CellRef::new(0, 86, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0085() {
    let a = CellRef::new(1, 85, 0);
    let b = CellRef::new(1, 86, 0);
    let c = CellRef::new(1, 87, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0086() {
    let a = CellRef::new(2, 86, 0);
    let b = CellRef::new(2, 87, 0);
    let c = CellRef::new(2, 88, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0087() {
    let a = CellRef::new(3, 87, 0);
    let b = CellRef::new(3, 88, 0);
    let c = CellRef::new(3, 89, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0088() {
    let a = CellRef::new(4, 88, 0);
    let b = CellRef::new(4, 89, 0);
    let c = CellRef::new(4, 90, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0089() {
    let a = CellRef::new(5, 89, 0);
    let b = CellRef::new(5, 90, 0);
    let c = CellRef::new(5, 91, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0090() {
    let a = CellRef::new(6, 90, 0);
    let b = CellRef::new(6, 91, 0);
    let c = CellRef::new(6, 92, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0091() {
    let a = CellRef::new(0, 91, 0);
    let b = CellRef::new(0, 92, 0);
    let c = CellRef::new(0, 93, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0092() {
    let a = CellRef::new(1, 92, 0);
    let b = CellRef::new(1, 93, 0);
    let c = CellRef::new(1, 94, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0093() {
    let a = CellRef::new(2, 93, 0);
    let b = CellRef::new(2, 94, 0);
    let c = CellRef::new(2, 95, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0094() {
    let a = CellRef::new(3, 94, 0);
    let b = CellRef::new(3, 95, 0);
    let c = CellRef::new(3, 96, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0095() {
    let a = CellRef::new(4, 95, 0);
    let b = CellRef::new(4, 96, 0);
    let c = CellRef::new(4, 97, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0096() {
    let a = CellRef::new(5, 96, 0);
    let b = CellRef::new(5, 97, 0);
    let c = CellRef::new(5, 98, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0097() {
    let a = CellRef::new(6, 97, 0);
    let b = CellRef::new(6, 98, 0);
    let c = CellRef::new(6, 99, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0098() {
    let a = CellRef::new(0, 98, 0);
    let b = CellRef::new(0, 99, 0);
    let c = CellRef::new(0, 100, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0099() {
    let a = CellRef::new(1, 99, 0);
    let b = CellRef::new(1, 100, 0);
    let c = CellRef::new(1, 101, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0100() {
    let a = CellRef::new(2, 100, 0);
    let b = CellRef::new(2, 101, 0);
    let c = CellRef::new(2, 102, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0101() {
    let a = CellRef::new(3, 101, 0);
    let b = CellRef::new(3, 102, 0);
    let c = CellRef::new(3, 103, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0102() {
    let a = CellRef::new(4, 102, 0);
    let b = CellRef::new(4, 103, 0);
    let c = CellRef::new(4, 104, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0103() {
    let a = CellRef::new(5, 103, 0);
    let b = CellRef::new(5, 104, 0);
    let c = CellRef::new(5, 105, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0104() {
    let a = CellRef::new(6, 104, 0);
    let b = CellRef::new(6, 105, 0);
    let c = CellRef::new(6, 106, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0105() {
    let a = CellRef::new(0, 105, 0);
    let b = CellRef::new(0, 106, 0);
    let c = CellRef::new(0, 107, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0106() {
    let a = CellRef::new(1, 106, 0);
    let b = CellRef::new(1, 107, 0);
    let c = CellRef::new(1, 108, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0107() {
    let a = CellRef::new(2, 107, 0);
    let b = CellRef::new(2, 108, 0);
    let c = CellRef::new(2, 109, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0108() {
    let a = CellRef::new(3, 108, 0);
    let b = CellRef::new(3, 109, 0);
    let c = CellRef::new(3, 110, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0109() {
    let a = CellRef::new(4, 109, 0);
    let b = CellRef::new(4, 110, 0);
    let c = CellRef::new(4, 111, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0110() {
    let a = CellRef::new(5, 110, 0);
    let b = CellRef::new(5, 111, 0);
    let c = CellRef::new(5, 112, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0111() {
    let a = CellRef::new(6, 111, 0);
    let b = CellRef::new(6, 112, 0);
    let c = CellRef::new(6, 113, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0112() {
    let a = CellRef::new(0, 112, 0);
    let b = CellRef::new(0, 113, 0);
    let c = CellRef::new(0, 114, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0113() {
    let a = CellRef::new(1, 113, 0);
    let b = CellRef::new(1, 114, 0);
    let c = CellRef::new(1, 115, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0114() {
    let a = CellRef::new(2, 114, 0);
    let b = CellRef::new(2, 115, 0);
    let c = CellRef::new(2, 116, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0115() {
    let a = CellRef::new(3, 115, 0);
    let b = CellRef::new(3, 116, 0);
    let c = CellRef::new(3, 117, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0116() {
    let a = CellRef::new(4, 116, 0);
    let b = CellRef::new(4, 117, 0);
    let c = CellRef::new(4, 118, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0117() {
    let a = CellRef::new(5, 117, 0);
    let b = CellRef::new(5, 118, 0);
    let c = CellRef::new(5, 119, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0118() {
    let a = CellRef::new(6, 118, 0);
    let b = CellRef::new(6, 119, 0);
    let c = CellRef::new(6, 120, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0119() {
    let a = CellRef::new(0, 119, 0);
    let b = CellRef::new(0, 120, 0);
    let c = CellRef::new(0, 121, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0120() {
    let a = CellRef::new(1, 120, 0);
    let b = CellRef::new(1, 121, 0);
    let c = CellRef::new(1, 122, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0121() {
    let a = CellRef::new(2, 121, 0);
    let b = CellRef::new(2, 122, 0);
    let c = CellRef::new(2, 123, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0122() {
    let a = CellRef::new(3, 122, 0);
    let b = CellRef::new(3, 123, 0);
    let c = CellRef::new(3, 124, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0123() {
    let a = CellRef::new(4, 123, 0);
    let b = CellRef::new(4, 124, 0);
    let c = CellRef::new(4, 125, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0124() {
    let a = CellRef::new(5, 124, 0);
    let b = CellRef::new(5, 125, 0);
    let c = CellRef::new(5, 126, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0125() {
    let a = CellRef::new(6, 125, 0);
    let b = CellRef::new(6, 126, 0);
    let c = CellRef::new(6, 127, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0126() {
    let a = CellRef::new(0, 126, 0);
    let b = CellRef::new(0, 127, 0);
    let c = CellRef::new(0, 128, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0127() {
    let a = CellRef::new(1, 127, 0);
    let b = CellRef::new(1, 128, 0);
    let c = CellRef::new(1, 129, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0128() {
    let a = CellRef::new(2, 128, 0);
    let b = CellRef::new(2, 129, 0);
    let c = CellRef::new(2, 130, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0129() {
    let a = CellRef::new(3, 129, 0);
    let b = CellRef::new(3, 130, 0);
    let c = CellRef::new(3, 131, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0130() {
    let a = CellRef::new(4, 130, 0);
    let b = CellRef::new(4, 131, 0);
    let c = CellRef::new(4, 132, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0131() {
    let a = CellRef::new(5, 131, 0);
    let b = CellRef::new(5, 132, 0);
    let c = CellRef::new(5, 133, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0132() {
    let a = CellRef::new(6, 132, 0);
    let b = CellRef::new(6, 133, 0);
    let c = CellRef::new(6, 134, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0133() {
    let a = CellRef::new(0, 133, 0);
    let b = CellRef::new(0, 134, 0);
    let c = CellRef::new(0, 135, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0134() {
    let a = CellRef::new(1, 134, 0);
    let b = CellRef::new(1, 135, 0);
    let c = CellRef::new(1, 136, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0135() {
    let a = CellRef::new(2, 135, 0);
    let b = CellRef::new(2, 136, 0);
    let c = CellRef::new(2, 137, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0136() {
    let a = CellRef::new(3, 136, 0);
    let b = CellRef::new(3, 137, 0);
    let c = CellRef::new(3, 138, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0137() {
    let a = CellRef::new(4, 137, 0);
    let b = CellRef::new(4, 138, 0);
    let c = CellRef::new(4, 139, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0138() {
    let a = CellRef::new(5, 138, 0);
    let b = CellRef::new(5, 139, 0);
    let c = CellRef::new(5, 140, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0139() {
    let a = CellRef::new(6, 139, 0);
    let b = CellRef::new(6, 140, 0);
    let c = CellRef::new(6, 141, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0140() {
    let a = CellRef::new(0, 140, 0);
    let b = CellRef::new(0, 141, 0);
    let c = CellRef::new(0, 142, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0141() {
    let a = CellRef::new(1, 141, 0);
    let b = CellRef::new(1, 142, 0);
    let c = CellRef::new(1, 143, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0142() {
    let a = CellRef::new(2, 142, 0);
    let b = CellRef::new(2, 143, 0);
    let c = CellRef::new(2, 144, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0143() {
    let a = CellRef::new(3, 143, 0);
    let b = CellRef::new(3, 144, 0);
    let c = CellRef::new(3, 145, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0144() {
    let a = CellRef::new(4, 144, 0);
    let b = CellRef::new(4, 145, 0);
    let c = CellRef::new(4, 146, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0145() {
    let a = CellRef::new(5, 145, 0);
    let b = CellRef::new(5, 146, 0);
    let c = CellRef::new(5, 147, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0146() {
    let a = CellRef::new(6, 146, 0);
    let b = CellRef::new(6, 147, 0);
    let c = CellRef::new(6, 148, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0147() {
    let a = CellRef::new(0, 147, 0);
    let b = CellRef::new(0, 148, 0);
    let c = CellRef::new(0, 149, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0148() {
    let a = CellRef::new(1, 148, 0);
    let b = CellRef::new(1, 149, 0);
    let c = CellRef::new(1, 150, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0149() {
    let a = CellRef::new(2, 149, 0);
    let b = CellRef::new(2, 150, 0);
    let c = CellRef::new(2, 151, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0150() {
    let a = CellRef::new(3, 150, 0);
    let b = CellRef::new(3, 151, 0);
    let c = CellRef::new(3, 152, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0151() {
    let a = CellRef::new(4, 151, 0);
    let b = CellRef::new(4, 152, 0);
    let c = CellRef::new(4, 153, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0152() {
    let a = CellRef::new(5, 152, 0);
    let b = CellRef::new(5, 153, 0);
    let c = CellRef::new(5, 154, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0153() {
    let a = CellRef::new(6, 153, 0);
    let b = CellRef::new(6, 154, 0);
    let c = CellRef::new(6, 155, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0154() {
    let a = CellRef::new(0, 154, 0);
    let b = CellRef::new(0, 155, 0);
    let c = CellRef::new(0, 156, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0155() {
    let a = CellRef::new(1, 155, 0);
    let b = CellRef::new(1, 156, 0);
    let c = CellRef::new(1, 157, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0156() {
    let a = CellRef::new(2, 156, 0);
    let b = CellRef::new(2, 157, 0);
    let c = CellRef::new(2, 158, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0157() {
    let a = CellRef::new(3, 157, 0);
    let b = CellRef::new(3, 158, 0);
    let c = CellRef::new(3, 159, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0158() {
    let a = CellRef::new(4, 158, 0);
    let b = CellRef::new(4, 159, 0);
    let c = CellRef::new(4, 160, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0159() {
    let a = CellRef::new(5, 159, 0);
    let b = CellRef::new(5, 160, 0);
    let c = CellRef::new(5, 161, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0160() {
    let a = CellRef::new(6, 160, 0);
    let b = CellRef::new(6, 161, 0);
    let c = CellRef::new(6, 162, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0161() {
    let a = CellRef::new(0, 161, 0);
    let b = CellRef::new(0, 162, 0);
    let c = CellRef::new(0, 163, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0162() {
    let a = CellRef::new(1, 162, 0);
    let b = CellRef::new(1, 163, 0);
    let c = CellRef::new(1, 164, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0163() {
    let a = CellRef::new(2, 163, 0);
    let b = CellRef::new(2, 164, 0);
    let c = CellRef::new(2, 165, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0164() {
    let a = CellRef::new(3, 164, 0);
    let b = CellRef::new(3, 165, 0);
    let c = CellRef::new(3, 166, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0165() {
    let a = CellRef::new(4, 165, 0);
    let b = CellRef::new(4, 166, 0);
    let c = CellRef::new(4, 167, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0166() {
    let a = CellRef::new(5, 166, 0);
    let b = CellRef::new(5, 167, 0);
    let c = CellRef::new(5, 168, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0167() {
    let a = CellRef::new(6, 167, 0);
    let b = CellRef::new(6, 168, 0);
    let c = CellRef::new(6, 169, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0168() {
    let a = CellRef::new(0, 168, 0);
    let b = CellRef::new(0, 169, 0);
    let c = CellRef::new(0, 170, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0169() {
    let a = CellRef::new(1, 169, 0);
    let b = CellRef::new(1, 170, 0);
    let c = CellRef::new(1, 171, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0170() {
    let a = CellRef::new(2, 170, 0);
    let b = CellRef::new(2, 171, 0);
    let c = CellRef::new(2, 172, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0171() {
    let a = CellRef::new(3, 171, 0);
    let b = CellRef::new(3, 172, 0);
    let c = CellRef::new(3, 173, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0172() {
    let a = CellRef::new(4, 172, 0);
    let b = CellRef::new(4, 173, 0);
    let c = CellRef::new(4, 174, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0173() {
    let a = CellRef::new(5, 173, 0);
    let b = CellRef::new(5, 174, 0);
    let c = CellRef::new(5, 175, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0174() {
    let a = CellRef::new(6, 174, 0);
    let b = CellRef::new(6, 175, 0);
    let c = CellRef::new(6, 176, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0175() {
    let a = CellRef::new(0, 175, 0);
    let b = CellRef::new(0, 176, 0);
    let c = CellRef::new(0, 177, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0176() {
    let a = CellRef::new(1, 176, 0);
    let b = CellRef::new(1, 177, 0);
    let c = CellRef::new(1, 178, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0177() {
    let a = CellRef::new(2, 177, 0);
    let b = CellRef::new(2, 178, 0);
    let c = CellRef::new(2, 179, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0178() {
    let a = CellRef::new(3, 178, 0);
    let b = CellRef::new(3, 179, 0);
    let c = CellRef::new(3, 180, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0179() {
    let a = CellRef::new(4, 179, 0);
    let b = CellRef::new(4, 180, 0);
    let c = CellRef::new(4, 181, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0180() {
    let a = CellRef::new(5, 180, 0);
    let b = CellRef::new(5, 181, 0);
    let c = CellRef::new(5, 182, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0181() {
    let a = CellRef::new(6, 181, 0);
    let b = CellRef::new(6, 182, 0);
    let c = CellRef::new(6, 183, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0182() {
    let a = CellRef::new(0, 182, 0);
    let b = CellRef::new(0, 183, 0);
    let c = CellRef::new(0, 184, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0183() {
    let a = CellRef::new(1, 183, 0);
    let b = CellRef::new(1, 184, 0);
    let c = CellRef::new(1, 185, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0184() {
    let a = CellRef::new(2, 184, 0);
    let b = CellRef::new(2, 185, 0);
    let c = CellRef::new(2, 186, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0185() {
    let a = CellRef::new(3, 185, 0);
    let b = CellRef::new(3, 186, 0);
    let c = CellRef::new(3, 187, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0186() {
    let a = CellRef::new(4, 186, 0);
    let b = CellRef::new(4, 187, 0);
    let c = CellRef::new(4, 188, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0187() {
    let a = CellRef::new(5, 187, 0);
    let b = CellRef::new(5, 188, 0);
    let c = CellRef::new(5, 189, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0188() {
    let a = CellRef::new(6, 188, 0);
    let b = CellRef::new(6, 189, 0);
    let c = CellRef::new(6, 190, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0189() {
    let a = CellRef::new(0, 189, 0);
    let b = CellRef::new(0, 190, 0);
    let c = CellRef::new(0, 191, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0190() {
    let a = CellRef::new(1, 190, 0);
    let b = CellRef::new(1, 191, 0);
    let c = CellRef::new(1, 192, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0191() {
    let a = CellRef::new(2, 191, 0);
    let b = CellRef::new(2, 192, 0);
    let c = CellRef::new(2, 193, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0192() {
    let a = CellRef::new(3, 192, 0);
    let b = CellRef::new(3, 193, 0);
    let c = CellRef::new(3, 194, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0193() {
    let a = CellRef::new(4, 193, 0);
    let b = CellRef::new(4, 194, 0);
    let c = CellRef::new(4, 195, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0194() {
    let a = CellRef::new(5, 194, 0);
    let b = CellRef::new(5, 195, 0);
    let c = CellRef::new(5, 196, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0195() {
    let a = CellRef::new(6, 195, 0);
    let b = CellRef::new(6, 196, 0);
    let c = CellRef::new(6, 197, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0196() {
    let a = CellRef::new(0, 196, 0);
    let b = CellRef::new(0, 197, 0);
    let c = CellRef::new(0, 198, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0197() {
    let a = CellRef::new(1, 197, 0);
    let b = CellRef::new(1, 198, 0);
    let c = CellRef::new(1, 199, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0198() {
    let a = CellRef::new(2, 198, 0);
    let b = CellRef::new(2, 199, 0);
    let c = CellRef::new(2, 200, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0199() {
    let a = CellRef::new(3, 199, 0);
    let b = CellRef::new(3, 200, 0);
    let c = CellRef::new(3, 201, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0200() {
    let a = CellRef::new(4, 200, 0);
    let b = CellRef::new(4, 201, 0);
    let c = CellRef::new(4, 202, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0201() {
    let a = CellRef::new(5, 201, 0);
    let b = CellRef::new(5, 202, 0);
    let c = CellRef::new(5, 203, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0202() {
    let a = CellRef::new(6, 202, 0);
    let b = CellRef::new(6, 203, 0);
    let c = CellRef::new(6, 204, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0203() {
    let a = CellRef::new(0, 203, 0);
    let b = CellRef::new(0, 204, 0);
    let c = CellRef::new(0, 205, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0204() {
    let a = CellRef::new(1, 204, 0);
    let b = CellRef::new(1, 205, 0);
    let c = CellRef::new(1, 206, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0205() {
    let a = CellRef::new(2, 205, 0);
    let b = CellRef::new(2, 206, 0);
    let c = CellRef::new(2, 207, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0206() {
    let a = CellRef::new(3, 206, 0);
    let b = CellRef::new(3, 207, 0);
    let c = CellRef::new(3, 208, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0207() {
    let a = CellRef::new(4, 207, 0);
    let b = CellRef::new(4, 208, 0);
    let c = CellRef::new(4, 209, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0208() {
    let a = CellRef::new(5, 208, 0);
    let b = CellRef::new(5, 209, 0);
    let c = CellRef::new(5, 210, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0209() {
    let a = CellRef::new(6, 209, 0);
    let b = CellRef::new(6, 210, 0);
    let c = CellRef::new(6, 211, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0210() {
    let a = CellRef::new(0, 210, 0);
    let b = CellRef::new(0, 211, 0);
    let c = CellRef::new(0, 212, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0211() {
    let a = CellRef::new(1, 211, 0);
    let b = CellRef::new(1, 212, 0);
    let c = CellRef::new(1, 213, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0212() {
    let a = CellRef::new(2, 212, 0);
    let b = CellRef::new(2, 213, 0);
    let c = CellRef::new(2, 214, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0213() {
    let a = CellRef::new(3, 213, 0);
    let b = CellRef::new(3, 214, 0);
    let c = CellRef::new(3, 215, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0214() {
    let a = CellRef::new(4, 214, 0);
    let b = CellRef::new(4, 215, 0);
    let c = CellRef::new(4, 216, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0215() {
    let a = CellRef::new(5, 215, 0);
    let b = CellRef::new(5, 216, 0);
    let c = CellRef::new(5, 217, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0216() {
    let a = CellRef::new(6, 216, 0);
    let b = CellRef::new(6, 217, 0);
    let c = CellRef::new(6, 218, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0217() {
    let a = CellRef::new(0, 217, 0);
    let b = CellRef::new(0, 218, 0);
    let c = CellRef::new(0, 219, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0218() {
    let a = CellRef::new(1, 218, 0);
    let b = CellRef::new(1, 219, 0);
    let c = CellRef::new(1, 220, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0219() {
    let a = CellRef::new(2, 219, 0);
    let b = CellRef::new(2, 220, 0);
    let c = CellRef::new(2, 221, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0220() {
    let a = CellRef::new(3, 220, 0);
    let b = CellRef::new(3, 221, 0);
    let c = CellRef::new(3, 222, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0221() {
    let a = CellRef::new(4, 221, 0);
    let b = CellRef::new(4, 222, 0);
    let c = CellRef::new(4, 223, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0222() {
    let a = CellRef::new(5, 222, 0);
    let b = CellRef::new(5, 223, 0);
    let c = CellRef::new(5, 224, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0223() {
    let a = CellRef::new(6, 223, 0);
    let b = CellRef::new(6, 224, 0);
    let c = CellRef::new(6, 225, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0224() {
    let a = CellRef::new(0, 224, 0);
    let b = CellRef::new(0, 225, 0);
    let c = CellRef::new(0, 226, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0225() {
    let a = CellRef::new(1, 225, 0);
    let b = CellRef::new(1, 226, 0);
    let c = CellRef::new(1, 227, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0226() {
    let a = CellRef::new(2, 226, 0);
    let b = CellRef::new(2, 227, 0);
    let c = CellRef::new(2, 228, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0227() {
    let a = CellRef::new(3, 227, 0);
    let b = CellRef::new(3, 228, 0);
    let c = CellRef::new(3, 229, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0228() {
    let a = CellRef::new(4, 228, 0);
    let b = CellRef::new(4, 229, 0);
    let c = CellRef::new(4, 230, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0229() {
    let a = CellRef::new(5, 229, 0);
    let b = CellRef::new(5, 230, 0);
    let c = CellRef::new(5, 231, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0230() {
    let a = CellRef::new(6, 230, 0);
    let b = CellRef::new(6, 231, 0);
    let c = CellRef::new(6, 232, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0231() {
    let a = CellRef::new(0, 231, 0);
    let b = CellRef::new(0, 232, 0);
    let c = CellRef::new(0, 233, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0232() {
    let a = CellRef::new(1, 232, 0);
    let b = CellRef::new(1, 233, 0);
    let c = CellRef::new(1, 234, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0233() {
    let a = CellRef::new(2, 233, 0);
    let b = CellRef::new(2, 234, 0);
    let c = CellRef::new(2, 235, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0234() {
    let a = CellRef::new(3, 234, 0);
    let b = CellRef::new(3, 235, 0);
    let c = CellRef::new(3, 236, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0235() {
    let a = CellRef::new(4, 235, 0);
    let b = CellRef::new(4, 236, 0);
    let c = CellRef::new(4, 237, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0236() {
    let a = CellRef::new(5, 236, 0);
    let b = CellRef::new(5, 237, 0);
    let c = CellRef::new(5, 238, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0237() {
    let a = CellRef::new(6, 237, 0);
    let b = CellRef::new(6, 238, 0);
    let c = CellRef::new(6, 239, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0238() {
    let a = CellRef::new(0, 238, 0);
    let b = CellRef::new(0, 239, 0);
    let c = CellRef::new(0, 240, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0239() {
    let a = CellRef::new(1, 239, 0);
    let b = CellRef::new(1, 240, 0);
    let c = CellRef::new(1, 241, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0240() {
    let a = CellRef::new(2, 240, 0);
    let b = CellRef::new(2, 241, 0);
    let c = CellRef::new(2, 242, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0241() {
    let a = CellRef::new(3, 241, 0);
    let b = CellRef::new(3, 242, 0);
    let c = CellRef::new(3, 243, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0242() {
    let a = CellRef::new(4, 242, 0);
    let b = CellRef::new(4, 243, 0);
    let c = CellRef::new(4, 244, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0243() {
    let a = CellRef::new(5, 243, 0);
    let b = CellRef::new(5, 244, 0);
    let c = CellRef::new(5, 245, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0244() {
    let a = CellRef::new(6, 244, 0);
    let b = CellRef::new(6, 245, 0);
    let c = CellRef::new(6, 246, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0245() {
    let a = CellRef::new(0, 245, 0);
    let b = CellRef::new(0, 246, 0);
    let c = CellRef::new(0, 247, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0246() {
    let a = CellRef::new(1, 246, 0);
    let b = CellRef::new(1, 247, 0);
    let c = CellRef::new(1, 248, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0247() {
    let a = CellRef::new(2, 247, 0);
    let b = CellRef::new(2, 248, 0);
    let c = CellRef::new(2, 249, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0248() {
    let a = CellRef::new(3, 248, 0);
    let b = CellRef::new(3, 249, 0);
    let c = CellRef::new(3, 250, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

#[test]
fn matrix_case_0249() {
    let a = CellRef::new(4, 249, 0);
    let b = CellRef::new(4, 250, 0);
    let c = CellRef::new(4, 251, 0);
    let mut graph = DependencyGraph::default();
    graph.set_dependencies(b, [a]).unwrap();
    graph.set_dependencies(c, [b]).unwrap();
    assert_eq!(graph.affected_cells(&[a], 8).unwrap().len(), 3);
    assert!(graph.validate_reverse_edges());
}

