//! Guarded financial spreadsheet functions using bounded floating-point iteration.
use crate::formula_ast::FormulaAstError;


const MAX_PERIODS: f64 = 100_000.0;

const MAX_ITERATIONS: usize = 128;

const TOLERANCE: f64 = 1e-10;


fn finite(value: f64) -> Result<f64, FormulaAstError> {
    if value.is_finite() { Ok(value) } else { Err(FormulaAstError::InvalidNumber) }
}
fn period(value: f64) -> Result<f64, FormulaAstError> {
    if value.is_finite() && value >= 0.0 && value <= MAX_PERIODS { Ok(value) }
    else { Err(FormulaAstError::Value) }
}
fn payment_type(value: f64) -> Result<f64, FormulaAstError> {
    if value == 0.0 || value == 1.0 { Ok(value) } else { Err(FormulaAstError::Value) }
}
fn annuity_factor(rate: f64, periods: f64) -> Result<f64, FormulaAstError> {
    if rate.abs() < f64::EPSILON { return Ok(periods);
 }
    finite(((1.0 + rate).powf(periods) - 1.0) / rate)
}

pub fn evaluate(name: &str, values: &[f64]) -> Result<f64, FormulaAstError> {
    let value = match name {
        "PV" if (3..=5).contains(&values.len()) => {
            let (rate, nper, pmt) = (values[0], period(values[1])?, values[2]);

            let fv = values.get(3).copied().unwrap_or(0.0);

            let kind = payment_type(values.get(4).copied().unwrap_or(0.0))?;

            if rate.abs() < f64::EPSILON { -(fv + pmt * nper) }
            else {
                let factor = (1.0 + rate).powf(nper);

                -(fv + pmt * (1.0 + rate * kind) * annuity_factor(rate, nper)?) / factor
            }
        }
        "FV" if (3..=5).contains(&values.len()) => {
            let (rate, nper, pmt) = (values[0], period(values[1])?, values[2]);

            let pv = values.get(3).copied().unwrap_or(0.0);

            let kind = payment_type(values.get(4).copied().unwrap_or(0.0))?;

            let factor = (1.0 + rate).powf(nper);

            if rate.abs() < f64::EPSILON { -(pv + pmt * nper) }
            else { -(pv * factor + pmt * (1.0 + rate * kind) * annuity_factor(rate, nper)?) }
        }
        "PMT" if (3..=5).contains(&values.len()) => {
            let (rate, nper, pv) = (values[0], period(values[1])?, values[2]);

            let fv = values.get(3).copied().unwrap_or(0.0);

            let kind = payment_type(values.get(4).copied().unwrap_or(0.0))?;

            if nper == 0.0 { return Err(FormulaAstError::Value);
 }
            if rate.abs() < f64::EPSILON { -(pv + fv) / nper }
            else {
                let factor = (1.0 + rate).powf(nper);

                let denominator = (1.0 + rate * kind) * (factor - 1.0);

                if denominator.abs() < f64::EPSILON { return Err(FormulaAstError::Value);
 }
                -(pv * factor + fv) * rate / denominator
            }
        }
        "NPER" if (3..=5).contains(&values.len()) => {
            let (rate, pmt, pv) = (values[0], values[1], values[2]);

            let fv = values.get(3).copied().unwrap_or(0.0);

            let kind = payment_type(values.get(4).copied().unwrap_or(0.0))?;

            if rate.abs() < f64::EPSILON {
                if pmt == 0.0 { return Err(FormulaAstError::DivisionByZero);
 }
                -(pv + fv) / pmt
            } else {
                let adjusted = pmt * (1.0 + rate * kind);

                let numerator = adjusted - fv * rate;

                let denominator = pv * rate + adjusted;

                if numerator <= 0.0 || denominator <= 0.0 || rate <= -1.0 { return Err(FormulaAstError::Value);
 }
                (numerator / denominator).ln() / (1.0 + rate).ln()
            }
        }
        "NPV" if values.len() >= 2 => {
            let rate = values[0];

            if rate <= -1.0 { return Err(FormulaAstError::Value);
 }
            values[1..].iter().enumerate().map(|(index, cash)| cash / (1.0 + rate).powi((index + 1) as i32)).sum()
        }
        "SLN" if values.len() == 3 => {
            let life = period(values[2])?;

            if life <= 0.0 { return Err(FormulaAstError::Value);
 }
            (values[0] - values[1]) / life
        }
        "SYD" if values.len() == 4 => {
            let life = period(values[2])?;

            let current = period(values[3])?;

            if life <= 0.0 || current < 1.0 || current > life { return Err(FormulaAstError::Value);
 }
            (values[0] - values[1]) * (life - current + 1.0) * 2.0 / (life * (life + 1.0))
        }
        "DDB" if (4..=5).contains(&values.len()) => {
            let cost = values[0];

            let salvage = values[1];

            let life = period(values[2])?;

            let current = period(values[3])?;

            let factor = values.get(4).copied().unwrap_or(2.0);

            if life <= 0.0 || current < 1.0 || current > life || factor <= 0.0 { return Err(FormulaAstError::Value);
 }
            let mut book = cost;

            let mut depreciation = 0.0;

            for _ in 1..=current as usize {
                depreciation = (book * factor / life).min((book - salvage).max(0.0));

                book -= depreciation;

            }
            depreciation
        }
        "IRR" if (2..=10_000).contains(&values.len()) => irr(values, 0.1)?,
        _ => return Err(FormulaAstError::InvalidArgumentCount),
    };

    finite(value)
}

fn irr(cash_flows: &[f64], guess: f64) -> Result<f64, FormulaAstError> {
    if !guess.is_finite() || guess <= -1.0 || guess > 10.0 { return Err(FormulaAstError::Value);
 }
    if !cash_flows.iter().any(|value| *value > 0.0) || !cash_flows.iter().any(|value| *value < 0.0) {
        return Err(FormulaAstError::Value);

    }
    let mut rate = guess;

    for _ in 0..MAX_ITERATIONS {
        if rate <= -0.999_999 { rate = -0.999_999;
 }
        let mut npv = 0.0;

        let mut derivative = 0.0;

        for (index, cash) in cash_flows.iter().enumerate() {
            let exponent = index as i32;

            let factor = (1.0 + rate).powi(exponent);

            if factor == 0.0 || !factor.is_finite() { return Err(FormulaAstError::InvalidNumber);
 }
            npv += cash / factor;

            if index > 0 { derivative -= exponent as f64 * cash / ((1.0 + rate).powi(exponent + 1));
 }
        }
        if npv.abs() < TOLERANCE { return finite(rate);
 }
        if !derivative.is_finite() || derivative.abs() < 1e-14 { return Err(FormulaAstError::CalculationLimit);
 }
        let next = rate - npv / derivative;

        if !next.is_finite() || next <= -1.0 || next > 1_000.0 { return Err(FormulaAstError::CalculationLimit);
 }
        if (next - rate).abs() < TOLERANCE { return finite(next);
 }
        rate = next;

    }
    Err(FormulaAstError::CalculationLimit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn zero_rate_annuity_functions_are_consistent() {
        assert_eq!(evaluate("PV", &[0.0, 10.0, -100.0]).unwrap(), 1000.0);

        assert_eq!(evaluate("FV", &[0.0, 10.0, -100.0, 0.0]).unwrap(), 1000.0);

        assert_eq!(evaluate("PMT", &[0.0, 10.0, 1000.0]).unwrap(), -100.0);

        assert_eq!(evaluate("NPER", &[0.0, -100.0, 1000.0]).unwrap(), 10.0);

    }
    #[test] fn ordinary_annuity_payment_matches_known_value() {
        let payment = evaluate("PMT", &[0.1, 10.0, 1000.0]).unwrap();

        assert!((payment + 162.7453948825).abs() < 1e-8);

    }
    #[test] fn net_present_value_discounts_future_periods() {
        assert!((evaluate("NPV", &[0.1, -100.0, 60.0, 60.0]).unwrap() - 4.1322314049).abs() < 1e-8);

    }
    #[test] fn straight_line_and_accelerated_depreciation_are_bounded() {
        assert_eq!(evaluate("SLN", &[1000.0, 100.0, 9.0]).unwrap(), 100.0);

        assert_eq!(evaluate("SYD", &[1000.0, 100.0, 5.0, 1.0]).unwrap(), 300.0);

        assert_eq!(evaluate("DDB", &[1000.0, 100.0, 5.0, 1.0]).unwrap(), 400.0);

    }
    #[test] fn irr_converges_for_standard_cash_flow() {
        let result = evaluate("IRR", &[-100.0, 60.0, 60.0]).unwrap();

        assert!((result - 0.1306623863).abs() < 1e-7);

    }
    #[test] fn invalid_financial_inputs_fail_without_panicking() {
        assert_eq!(evaluate("SLN", &[100.0, 10.0, 0.0]), Err(FormulaAstError::Value));

        assert_eq!(evaluate("NPV", &[-1.0, 10.0]), Err(FormulaAstError::Value));

        assert_eq!(evaluate("IRR", &[-10.0, -20.0]), Err(FormulaAstError::Value));

    }
}
