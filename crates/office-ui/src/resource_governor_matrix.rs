use super::resource_governor::{decide,Activity,Pressure,RuntimeConditions,WorkDecision,WorkKind};
#[test]
fn matrix_case_0000() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0001() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0002() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0003() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0004() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0005() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0006() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0007() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0008() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0009() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0010() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0011() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0012() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0013() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0014() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0015() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0016() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0017() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0018() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0019() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0020() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0021() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0022() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0023() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0024() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0025() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0026() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0027() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0028() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0029() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0030() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0031() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0032() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0033() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0034() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0035() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0036() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0037() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0038() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0039() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0040() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0041() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0042() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0043() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0044() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0045() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0046() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0047() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0048() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0049() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0050() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0051() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0052() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0053() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0054() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0055() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0056() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0057() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0058() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0059() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0060() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0061() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0062() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0063() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0064() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0065() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0066() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0067() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0068() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0069() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0070() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0071() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0072() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0073() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0074() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0075() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0076() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0077() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0078() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0079() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0080() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0081() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0082() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0083() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0084() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0085() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0086() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0087() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0088() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0089() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0090() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0091() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0092() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0093() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0094() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0095() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0096() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0097() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0098() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0099() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0100() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0101() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0102() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0103() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0104() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0105() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0106() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0107() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0108() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0109() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0110() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0111() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0112() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0113() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0114() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0115() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0116() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0117() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0118() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0119() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0120() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0121() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0122() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0123() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0124() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0125() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0126() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0127() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0128() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0129() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0130() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0131() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0132() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0133() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0134() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0135() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0136() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0137() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0138() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0139() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0140() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0141() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0142() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0143() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0144() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0145() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0146() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0147() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0148() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0149() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0150() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0151() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0152() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0153() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0154() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0155() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0156() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0157() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0158() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0159() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0160() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0161() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0162() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0163() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0164() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0165() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0166() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0167() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0168() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0169() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0170() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0171() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0172() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0173() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0174() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0175() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0176() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0177() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0178() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0179() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0180() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0181() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0182() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0183() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0184() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0185() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0186() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0187() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0188() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0189() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0190() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0191() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0192() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0193() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0194() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0195() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0196() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0197() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0198() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0199() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0200() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0201() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0202() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0203() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0204() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0205() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0206() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0207() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0208() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0209() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0210() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0211() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0212() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0213() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0214() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0215() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0216() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0217() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0218() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0219() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0220() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0221() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0222() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0223() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0224() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0225() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0226() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0227() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0228() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0229() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0230() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0231() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0232() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0233() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0234() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0235() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0236() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0237() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0238() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0239() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0240() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0241() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0242() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0243() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0244() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0245() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0246() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0247() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0248() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: true, thermal_throttling: false };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

#[test]
fn matrix_case_0249() {
    let conditions = RuntimeConditions { activity: Activity::Focused, pressure: Pressure::Critical, on_battery: false, thermal_throttling: true };
    let decision = decide(WorkKind::InputFeedback, conditions);
    assert!(matches!(decision, WorkDecision::Run(_)));
    if let WorkDecision::Run(budget) = decision {
        assert!(budget.max_milliseconds <= 2);
        assert!(!budget.allow_parallel);
    }
}

