//! Small, bounded performance instrumentation shared by all desktop apps.
//!
//! This module intentionally avoids a metrics backend, background thread or
//! per-frame allocation. Counters are opt-in and snapshots are cheap to read.

use std::collections::{BTreeMap, VecDeque};
use std::time::{Duration, Instant};

pub const MAX_METRICS: usize = 256;
pub const MAX_SAMPLES_PER_METRIC: usize = 120;
pub const MAX_METRIC_NAME_BYTES: usize = 96;
pub const DEFAULT_WARN_FRAME: Duration = Duration::from_millis(16);
pub const DEFAULT_WARN_OPERATION: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetricUnit { Count, Bytes, Microseconds, Milliseconds, Frames, Items }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetricSnapshot {
    pub name: String,
    pub unit: MetricUnit,
    pub samples: usize,
    pub latest: u64,
    pub minimum: u64,
    pub maximum: u64,
    pub average: u64,
    pub p95: u64,
}

#[derive(Clone, Debug)]
struct MetricSeries {
    unit: MetricUnit,
    samples: VecDeque<u64>,
    total: u128,
    latest: u64,
    minimum: u64,
    maximum: u64,
}

impl MetricSeries {
    fn new(unit: MetricUnit) -> Self {
        Self { unit, samples: VecDeque::new(), total: 0, latest: 0, minimum: u64::MAX, maximum: 0 }
    }
    fn push(&mut self, value: u64) {
        if self.samples.len() == MAX_SAMPLES_PER_METRIC {
            if let Some(removed) = self.samples.pop_front() { self.total = self.total.saturating_sub(removed as u128); }
        }
        self.samples.push_back(value);
        self.total = self.total.saturating_add(value as u128);
        self.latest = value;
        self.minimum = self.minimum.min(value);
        self.maximum = self.maximum.max(value);
    }
    fn snapshot(&self, name: &str) -> MetricSnapshot {
        let mut sorted: Vec<u64> = self.samples.iter().copied().collect();
        sorted.sort_unstable();
        let p95 = if sorted.is_empty() { 0 } else { sorted[((sorted.len()-1)*95)/100] };
        let minimum = sorted.first().copied().unwrap_or(0);
        MetricSnapshot {
            name:name.to_owned(), unit:self.unit, samples:sorted.len(), latest:self.latest,
            minimum, maximum:self.maximum, average:if sorted.is_empty(){0}else{(self.total/sorted.len() as u128) as u64}, p95,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PerformanceMonitor { metrics: BTreeMap<String, MetricSeries>, enabled: bool }

impl PerformanceMonitor {
    pub fn new(enabled: bool) -> Self { Self { metrics:BTreeMap::new(), enabled } }
    pub fn enabled(&self) -> bool { self.enabled }
    pub fn set_enabled(&mut self, enabled: bool) { self.enabled = enabled; }
    pub fn record(&mut self, name: &str, unit: MetricUnit, value: u64) -> bool {
        if !self.enabled || name.is_empty() || name.len() > MAX_METRIC_NAME_BYTES { return false; }
        if !self.metrics.contains_key(name) && self.metrics.len() >= MAX_METRICS { return false; }
        let metric = self.metrics.entry(name.to_owned()).or_insert_with(|| MetricSeries::new(unit));
        if metric.unit != unit { return false; }
        metric.push(value);
        true
    }
    pub fn increment(&mut self, name: &str, amount: u64) -> bool {
        let current = self.metrics.get(name).map(|metric|metric.latest).unwrap_or(0);
        self.record(name,MetricUnit::Count,current.saturating_add(amount))
    }
    pub fn snapshot(&self, name: &str) -> Option<MetricSnapshot> { self.metrics.get(name).map(|metric|metric.snapshot(name)) }
    pub fn snapshots(&self) -> Vec<MetricSnapshot> { self.metrics.iter().map(|(name,metric)|metric.snapshot(name)).collect() }
    pub fn remove(&mut self, name: &str) -> bool { self.metrics.remove(name).is_some() }
    pub fn clear(&mut self) { self.metrics.clear(); }
    pub fn metric_count(&self) -> usize { self.metrics.len() }
}

pub struct ScopedTimer<'a> {
    monitor: &'a mut PerformanceMonitor,
    name: String,
    started: Instant,
    unit: MetricUnit,
}

impl<'a> ScopedTimer<'a> {
    pub fn new(monitor: &'a mut PerformanceMonitor, name: &str) -> Option<Self> {
        if !monitor.enabled || name.is_empty() || name.len() > MAX_METRIC_NAME_BYTES { return None; }
        Some(Self { monitor, name:name.to_owned(), started:Instant::now(), unit:MetricUnit::Microseconds })
    }
    pub fn finish(self) -> Duration {
        let elapsed = self.started.elapsed();
        let micros = elapsed.as_micros().min(u64::MAX as u128) as u64;
        self.monitor.record(&self.name,self.unit,micros);
        elapsed
    }
}

impl Drop for ScopedTimer<'_> {
    fn drop(&mut self) {
        let micros = self.started.elapsed().as_micros().min(u64::MAX as u128) as u64;
        let _ = self.monitor.record(&self.name,self.unit,micros);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResourceBudget {
    pub soft_bytes: u64,
    pub hard_bytes: u64,
    pub soft_items: usize,
    pub hard_items: usize,
}

impl ResourceBudget {
    pub fn validate(self) -> Result<(), BudgetError> {
        if self.soft_bytes > self.hard_bytes || self.soft_items > self.hard_items || self.hard_bytes == 0 || self.hard_items == 0 {
            return Err(BudgetError::InvalidBudget);
        }
        Ok(())
    }
    pub fn assess(self, bytes: u64, items: usize) -> BudgetStatus {
        if bytes > self.hard_bytes || items > self.hard_items { BudgetStatus::Reject }
        else if bytes > self.soft_bytes || items > self.soft_items { BudgetStatus::Warn }
        else { BudgetStatus::Accept }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BudgetStatus { Accept, Warn, Reject }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BudgetError { InvalidBudget }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FrameBudget {
    pub target_micros: u64,
    pub warning_micros: u64,
    pub critical_micros: u64,
}

impl Default for FrameBudget {
    fn default() -> Self { Self { target_micros:16_667, warning_micros:25_000, critical_micros:50_000 } }
}

impl FrameBudget {
    pub fn classify(&self, elapsed: Duration) -> FrameHealth {
        let micros=elapsed.as_micros().min(u64::MAX as u128) as u64;
        if micros <= self.target_micros { FrameHealth::Healthy }
        else if micros <= self.warning_micros { FrameHealth::Slow }
        else if micros <= self.critical_micros { FrameHealth::VerySlow }
        else { FrameHealth::Critical }
    }
    pub fn recommended_idle_delay(&self, health: FrameHealth) -> Duration {
        match health {
            FrameHealth::Healthy => Duration::from_millis(16),
            FrameHealth::Slow => Duration::from_millis(24),
            FrameHealth::VerySlow => Duration::from_millis(40),
            FrameHealth::Critical => Duration::from_millis(80),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameHealth { Healthy, Slow, VerySlow, Critical }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn disabled_monitor_does_not_create_metrics() {
        let mut monitor=PerformanceMonitor::default();
        assert!(!monitor.record("paint",MetricUnit::Count,1));
        assert_eq!(monitor.metric_count(),0);
    }
    #[test] fn series_is_bounded_and_reports_percentile() {
        let mut monitor=PerformanceMonitor::new(true);
        for value in 1..=200 { assert!(monitor.record("paint",MetricUnit::Microseconds,value)); }
        let snapshot=monitor.snapshot("paint").unwrap();
        assert_eq!(snapshot.samples,MAX_SAMPLES_PER_METRIC);
        assert_eq!(snapshot.minimum,81);
        assert!(snapshot.p95>=190);
    }
    #[test] fn metric_unit_cannot_change_midstream() {
        let mut monitor=PerformanceMonitor::new(true);
        assert!(monitor.record("memory",MetricUnit::Bytes,10));
        assert!(!monitor.record("memory",MetricUnit::Count,1));
    }
    #[test] fn resource_budget_distinguishes_warning_and_rejection() {
        let budget=ResourceBudget{soft_bytes:100,hard_bytes:200,soft_items:10,hard_items:20};
        assert_eq!(budget.assess(80,8),BudgetStatus::Accept);
        assert_eq!(budget.assess(150,8),BudgetStatus::Warn);
        assert_eq!(budget.assess(201,8),BudgetStatus::Reject);
    }
    #[test] fn frame_budget_classifies_slow_frames() {
        let budget=FrameBudget::default();
        assert_eq!(budget.classify(Duration::from_millis(10)),FrameHealth::Healthy);
        assert_eq!(budget.classify(Duration::from_millis(30)),FrameHealth::VerySlow);
    }
    #[test] fn increment_uses_saturating_arithmetic() {
        let mut monitor=PerformanceMonitor::new(true);
        monitor.record("events",MetricUnit::Count,u64::MAX);
        assert!(monitor.increment("events",1));
        assert_eq!(monitor.snapshot("events").unwrap().latest,u64::MAX);
    }
}
