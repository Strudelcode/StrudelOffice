//! Bounded chart-data preparation, deterministic axes and lightweight egui rendering.
//!
//! The chart model is independent from workbook storage. It owns only the
//! selected points and can be discarded/rebuilt without touching cell data.
use crate::workbook::{CellInput, CellValue, FormulaError, Worksheet};
use eframe::egui;

pub const MAX_CHART_POINTS: usize = 10_000;
pub const MAX_CHART_SERIES: usize = 32;
pub const DEFAULT_CHART_WIDTH: f32 = 720.0;
pub const DEFAULT_CHART_HEIGHT: f32 = 420.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartKind { Column, Bar, Line, Area, Scatter, Pie }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegendPosition { None, Top, Bottom, Left, Right }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxisScale { Linear, Logarithmic }

#[derive(Debug, Clone, PartialEq)]
pub struct ChartRange {
    pub category_column: u32,
    pub value_columns: Vec<u32>,
    pub first_row: u32,
    pub last_row: u32,
    pub header_row: Option<u32>,
    pub x_value_column: Option<u32>,
}

impl ChartRange {
    pub fn validate(&self) -> Result<(), ChartError> {
        if self.first_row == 0 || self.last_row < self.first_row
            || self.last_row.saturating_sub(self.first_row) as usize + 1 > MAX_CHART_POINTS {
            return Err(ChartError::RangeLimit);
        }
        if self.category_column == 0 || self.category_column > 16_384
            || self.value_columns.is_empty() || self.value_columns.len() > MAX_CHART_SERIES
            || self.value_columns.iter().any(|column| *column == 0 || *column > 16_384)
            || self.x_value_column.is_some_and(|column| column == 0 || column > 16_384) {
            return Err(ChartError::InvalidRange);
        }
        let mut unique = self.value_columns.clone();
        unique.sort_unstable();
        unique.dedup();
        if unique.len() != self.value_columns.len() { return Err(ChartError::InvalidRange); }
        if self.header_row.is_some_and(|row| row == 0 || row < self.first_row || row > self.last_row) {
            return Err(ChartError::InvalidRange);
        }
        Ok(())
    }

    pub fn row_count(&self) -> usize {
        self.last_row.saturating_sub(self.first_row) as usize + 1
            - usize::from(self.header_row.is_some())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChartPoint {
    pub category: String,
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChartSeries {
    pub name: String,
    pub points: Vec<ChartPoint>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChartData {
    pub kind: ChartKind,
    pub title: String,
    pub series: Vec<ChartSeries>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChartError {
    InvalidRange,
    RangeLimit,
    EmptyData,
    InvalidValue,
    UnsupportedScale,
    InvalidDimensions,
    TooManySeries,
}

impl std::fmt::Display for ChartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidRange => "chart range is invalid",
            Self::RangeLimit => "chart range exceeds the supported point limit",
            Self::EmptyData => "chart range does not contain usable data",
            Self::InvalidValue => "chart contains a non-finite or invalid numeric value",
            Self::UnsupportedScale => "logarithmic axes require positive values",
            Self::InvalidDimensions => "chart dimensions are outside the supported range",
            Self::TooManySeries => "chart contains too many data series",
        })
    }
}
impl std::error::Error for ChartError {}

fn column_name(mut column: u32) -> String {
    let mut name = String::new();
    while column > 0 {
        let remainder = ((column - 1) % 26) as u8;
        name.insert(0, char::from(b'A' + remainder));
        column = (column - 1) / 26;
    }
    name
}
fn address(row: u32, column: u32) -> String { format!("{}{}", column_name(column), row) }

fn cell_label(sheet: &Worksheet, row: u32, column: u32) -> Result<String, ChartError> {
    match sheet.input(&address(row, column)).map_err(|_| ChartError::InvalidValue)? {
        CellInput::Blank => Ok(row.to_string()),
        CellInput::Text(value) => Ok(value),
        CellInput::Number(value) => Ok(format_number(value)),
        CellInput::Formula(_) => match sheet.value(&address(row, column)).map_err(|_| ChartError::InvalidValue)? {
            CellValue::Text(value) => Ok(value),
            CellValue::Number(value) => Ok(format_number(value)),
        },
    }
}
fn numeric_value(sheet: &Worksheet, row: u32, column: u32) -> Result<Option<f64>, ChartError> {
    match sheet.input(&address(row, column)).map_err(|_| ChartError::InvalidValue)? {
        CellInput::Blank | CellInput::Text(_) => Ok(None),
        CellInput::Number(value) => if value.is_finite() { Ok(Some(value)) } else { Err(ChartError::InvalidValue) },
        CellInput::Formula(_) => match sheet.value(&address(row, column)).map_err(|_| ChartError::InvalidValue)? {
            CellValue::Number(value) if value.is_finite() => Ok(Some(value)),
            CellValue::Number(_) => Err(ChartError::InvalidValue),
            CellValue::Text(_) => Ok(None),
        },
    }
}
fn format_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 { format!("{value:.0}") }
    else { format!("{value:.3}").trim_end_matches('0').trim_end_matches('.').to_owned() }
}

impl ChartData {
    pub fn from_worksheet(
        sheet: &Worksheet,
        range: &ChartRange,
        kind: ChartKind,
        title: impl Into<String>,
    ) -> Result<Self, ChartError> {
        range.validate()?;
        if matches!(kind, ChartKind::Pie) && range.value_columns.len() != 1 {
            return Err(ChartError::TooManySeries);
        }
        if matches!(kind, ChartKind::Scatter) && range.x_value_column.is_none() {
            return Err(ChartError::InvalidRange);
        }
        let mut series = Vec::with_capacity(range.value_columns.len());
        for (series_index, column) in range.value_columns.iter().copied().enumerate() {
            let name = match range.header_row {
                Some(row) => cell_label(sheet, row, column)?,
                None => format!("Series {}", series_index + 1),
            };
            let mut points = Vec::with_capacity(range.row_count());
            for row in range.first_row..=range.last_row {
                if Some(row) == range.header_row { continue; }
                let category = cell_label(sheet, row, range.category_column)?;
                let Some(y) = numeric_value(sheet, row, column)? else { continue; };
                let x = if let Some(x_column) = range.x_value_column {
                    numeric_value(sheet, row, x_column)?.ok_or(ChartError::InvalidValue)?
                } else {
                    points.len() as f64 + 1.0
                };
                if !x.is_finite() || !y.is_finite() { return Err(ChartError::InvalidValue); }
                points.push(ChartPoint { category, x, y });
                if points.len() > MAX_CHART_POINTS { return Err(ChartError::RangeLimit); }
            }
            if !points.is_empty() { series.push(ChartSeries { name, points }); }
        }
        if series.is_empty() { return Err(ChartError::EmptyData); }
        Ok(Self { kind, title: title.into(), series })
    }

    pub fn point_count(&self) -> usize { self.series.iter().map(|series| series.points.len()).sum() }
    pub fn y_bounds(&self) -> Option<(f64, f64)> {
        let mut values = self.series.iter().flat_map(|series| series.points.iter()).map(|point| point.y);
        let first = values.next()?;
        Some(values.fold((first, first), |(min, max), value| (min.min(value), max.max(value))))
    }
    pub fn x_bounds(&self) -> Option<(f64, f64)> {
        let mut values = self.series.iter().flat_map(|series| series.points.iter()).map(|point| point.x);
        let first = values.next()?;
        Some(values.fold((first, first), |(min, max), value| (min.min(value), max.max(value))))
    }
    pub fn validate(&self) -> Result<(), ChartError> {
        if self.series.is_empty() { return Err(ChartError::EmptyData); }
        if self.series.len() > MAX_CHART_SERIES { return Err(ChartError::TooManySeries); }
        if self.point_count() > MAX_CHART_POINTS * MAX_CHART_SERIES { return Err(ChartError::RangeLimit); }
        if self.series.iter().any(|series| series.points.iter().any(|point| !point.x.is_finite() || !point.y.is_finite())) {
            return Err(ChartError::InvalidValue);
        }
        if self.kind == ChartKind::Pie && (self.series.len() != 1 || self.series[0].points.iter().any(|point| point.y < 0.0)) {
            return Err(ChartError::InvalidValue);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AxisOptions {
    pub scale: AxisScale,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub tick_count: usize,
    pub include_zero: bool,
}
impl Default for AxisOptions {
    fn default() -> Self {
        Self { scale: AxisScale::Linear, minimum: None, maximum: None, tick_count: 6, include_zero: true }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AxisTicks {
    pub minimum: f64,
    pub maximum: f64,
    pub step: f64,
    pub values: Vec<f64>,
}
impl AxisTicks {
    pub fn calculate(values: impl IntoIterator<Item = f64>, options: AxisOptions) -> Result<Self, ChartError> {
        if !(2..=20).contains(&options.tick_count) { return Err(ChartError::InvalidDimensions); }
        let values = values.into_iter().filter(|value| value.is_finite()).collect::<Vec<_>>();
        if values.is_empty() { return Err(ChartError::EmptyData); }
        let mut minimum = options.minimum.unwrap_or_else(|| values.iter().copied().fold(f64::INFINITY, f64::min));
        let mut maximum = options.maximum.unwrap_or_else(|| values.iter().copied().fold(f64::NEG_INFINITY, f64::max));
        if options.include_zero && options.scale == AxisScale::Linear {
            minimum = minimum.min(0.0);
            maximum = maximum.max(0.0);
        }
        if options.scale == AxisScale::Logarithmic {
            if values.iter().any(|value| *value <= 0.0) || minimum <= 0.0 || maximum <= 0.0 {
                return Err(ChartError::UnsupportedScale);
            }
            let low = minimum.log10().floor();
            let high = maximum.log10().ceil().max(low + 1.0);
            let ticks = (low as i32..=high as i32).map(|power| 10f64.powi(power)).collect::<Vec<_>>();
            return Ok(Self { minimum: 10f64.powf(low), maximum: 10f64.powf(high), step: 10.0, values: ticks });
        }
        if !minimum.is_finite() || !maximum.is_finite() || minimum > maximum { return Err(ChartError::InvalidValue); }
        if (maximum - minimum).abs() < f64::EPSILON {
            let padding = if maximum == 0.0 { 1.0 } else { maximum.abs() * 0.1 };
            minimum -= padding;
            maximum += padding;
        }
        let raw_step = (maximum - minimum) / (options.tick_count - 1) as f64;
        let magnitude = 10f64.powf(raw_step.abs().log10().floor());
        let normalized = raw_step / magnitude;
        let nice = if normalized <= 1.0 { 1.0 } else if normalized <= 2.0 { 2.0 }
            else if normalized <= 2.5 { 2.5 } else if normalized <= 5.0 { 5.0 } else { 10.0 };
        let step = nice * magnitude;
        let low = (minimum / step).floor() * step;
        let high = (maximum / step).ceil() * step;
        let count = (((high - low) / step).round() as usize).saturating_add(1).min(100);
        let ticks = (0..count).map(|index| low + index as f64 * step).collect();
        Ok(Self { minimum: low, maximum: high, step, values: ticks })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChartStyle {
    pub width: f32,
    pub height: f32,
    pub legend: LegendPosition,
    pub show_grid: bool,
    pub show_values: bool,
    pub show_points: bool,
    pub axis: AxisOptions,
    pub bar_gap: f32,
}
impl Default for ChartStyle {
    fn default() -> Self {
        Self { width: DEFAULT_CHART_WIDTH, height: DEFAULT_CHART_HEIGHT, legend: LegendPosition::Bottom,
            show_grid: true, show_values: false, show_points: true, axis: AxisOptions::default(), bar_gap: 0.18 }
    }
}
impl ChartStyle {
    pub fn validate(self) -> Result<Self, ChartError> {
        if !self.width.is_finite() || !self.height.is_finite()
            || !(240.0..=2_400.0).contains(&self.width) || !(180.0..=2_400.0).contains(&self.height)
            || !self.bar_gap.is_finite() || !(0.0..=0.8).contains(&self.bar_gap) {
            return Err(ChartError::InvalidDimensions);
        }
        Ok(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlotRect { pub left: f32, pub top: f32, pub width: f32, pub height: f32 }
impl PlotRect {
    pub fn right(self) -> f32 { self.left + self.width }
    pub fn bottom(self) -> f32 { self.top + self.height }
    pub fn map_x(self, value: f64, min: f64, max: f64) -> f32 {
        self.left + ((value - min) / (max - min)) as f32 * self.width
    }
    pub fn map_y(self, value: f64, min: f64, max: f64) -> f32 {
        self.bottom() - ((value - min) / (max - min)) as f32 * self.height
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ChartPrimitive {
    Line { from: [f32; 2], to: [f32; 2], width: f32, color: [u8; 4] },
    Rect { x: f32, y: f32, width: f32, height: f32, color: [u8; 4] },
    Circle { x: f32, y: f32, radius: f32, color: [u8; 4] },
    Polygon { points: Vec<[f32; 2]>, color: [u8; 4] },
    Text { x: f32, y: f32, value: String, size: f32, color: [u8; 4] },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChartScene {
    pub width: f32,
    pub height: f32,
    pub plot: PlotRect,
    pub primitives: Vec<ChartPrimitive>,
    pub labels: Vec<String>,
}
const PALETTE: [[u8; 4]; 12] = [
    [48, 120, 220, 255], [238, 105, 35, 255], [32, 180, 95, 255],
    [143, 92, 220, 255], [224, 72, 110, 255], [30, 170, 190, 255],
    [210, 160, 35, 255], [95, 110, 130, 255], [180, 90, 45, 255],
    [80, 155, 110, 255], [170, 120, 205, 255], [205, 95, 150, 255],
];

impl ChartScene {
    pub fn build(data: &ChartData, style: ChartStyle) -> Result<Self, ChartError> {
        data.validate()?;
        let style = style.validate()?;
        if data.kind == ChartKind::Pie { return Self::build_pie(data, style); }
        let y_values = data.series.iter().flat_map(|series| series.points.iter().map(|point| point.y));
        let axis = AxisTicks::calculate(y_values, style.axis)?;
        let x_bounds = if data.kind == ChartKind::Scatter {
            data.x_bounds().ok_or(ChartError::EmptyData)?
        } else { (0.0, data.series.iter().map(|series| series.points.len()).max().unwrap_or(1) as f64 + 1.0) };
        let plot = PlotRect { left: 64.0, top: 48.0, width: style.width - 92.0, height: style.height - 112.0 };
        let mut scene = Self { width: style.width, height: style.height, plot, primitives: Vec::new(), labels: Vec::new() };
        scene.primitives.push(ChartPrimitive::Text { x: style.width / 2.0, y: 12.0, value: data.title.clone(), size: 18.0, color: [30,30,30,255] });
        for tick in &axis.values {
            let y = plot.map_y(*tick, axis.minimum, axis.maximum);
            if style.show_grid {
                scene.primitives.push(ChartPrimitive::Line { from: [plot.left,y], to: [plot.right(),y], width: 0.7, color: [220,224,230,255] });
            }
            scene.primitives.push(ChartPrimitive::Text { x: 4.0, y: y - 7.0, value: format_number(*tick), size: 10.0, color: [90,95,105,255] });
        }
        scene.primitives.push(ChartPrimitive::Line { from: [plot.left,plot.top], to: [plot.left,plot.bottom()], width: 1.2, color: [80,85,95,255] });
        scene.primitives.push(ChartPrimitive::Line { from: [plot.left,plot.bottom()], to: [plot.right(),plot.bottom()], width: 1.2, color: [80,85,95,255] });
        match data.kind {
            ChartKind::Column | ChartKind::Bar => scene.build_bars(data, style, axis),
            ChartKind::Line | ChartKind::Area => scene.build_lines(data, style, axis, x_bounds),
            ChartKind::Scatter => scene.build_scatter(data, style, axis, x_bounds),
            ChartKind::Pie => unreachable!(),
        }
        if style.legend != LegendPosition::None { scene.build_legend(data, style); }
        Ok(scene)
    }

    fn build_bars(&mut self, data: &ChartData, style: ChartStyle, axis: AxisTicks) {
        let categories = data.series.iter().map(|series| series.points.len()).max().unwrap_or(1);
        let group_width = self.plot.width / categories.max(1) as f32;
        let series_width = group_width / data.series.len().max(1) as f32;
        let width = series_width * (1.0 - style.bar_gap);
        for (series_index, series) in data.series.iter().enumerate() {
            let color = PALETTE[series_index % PALETTE.len()];
            for (point_index, point) in series.points.iter().enumerate() {
                let x = self.plot.left + group_width * point_index as f32 + series_width * series_index as f32 + (series_width-width)/2.0;
                let y = self.plot.map_y(point.y, axis.minimum, axis.maximum);
                let zero = self.plot.map_y(0.0_f64.clamp(axis.minimum, axis.maximum), axis.minimum, axis.maximum);
                self.primitives.push(ChartPrimitive::Rect { x, y: y.min(zero), width, height: (zero-y).abs(), color });
                if style.show_values {
                    self.primitives.push(ChartPrimitive::Text { x, y: y-15.0, value: format_number(point.y), size: 9.0, color: [55,55,60,255] });
                }
                if series_index == 0 {
                    self.labels.push(point.category.clone());
                    self.primitives.push(ChartPrimitive::Text { x: x + width/2.0, y: self.plot.bottom()+7.0, value: point.category.clone(), size: 9.0, color: [70,75,85,255] });
                }
            }
        }
    }

    fn build_lines(&mut self, data: &ChartData, style: ChartStyle, axis: AxisTicks, x_bounds: (f64,f64)) {
        for (series_index, series) in data.series.iter().enumerate() {
            let color = PALETTE[series_index % PALETTE.len()];
            let points = series.points.iter().enumerate().map(|(index, point)| {
                let x_value = if data.kind == ChartKind::Scatter { point.x } else { index as f64 + 1.0 };
                [self.plot.map_x(x_value, x_bounds.0, x_bounds.1), self.plot.map_y(point.y, axis.minimum, axis.maximum)]
            }).collect::<Vec<_>>();
            if data.kind == ChartKind::Area && points.len() >= 2 {
                let mut polygon = points.clone();
                polygon.push([points.last().unwrap()[0], self.plot.map_y(0.0_f64.clamp(axis.minimum,axis.maximum),axis.minimum,axis.maximum)]);
                polygon.push([points[0][0], self.plot.map_y(0.0_f64.clamp(axis.minimum,axis.maximum),axis.minimum,axis.maximum)]);
                self.primitives.push(ChartPrimitive::Polygon { points: polygon, color: [color[0],color[1],color[2],70] });
            }
            for pair in points.windows(2) {
                self.primitives.push(ChartPrimitive::Line { from: pair[0], to: pair[1], width: 2.0, color });
            }
            if style.show_points {
                for point in points {
                    self.primitives.push(ChartPrimitive::Circle { x: point[0], y: point[1], radius: 3.5, color });
                }
            }
        }
    }

    fn build_scatter(&mut self, data: &ChartData, _style: ChartStyle, axis: AxisTicks, x_bounds: (f64,f64)) {
        let mut x_axis = AxisTicks::calculate(
            data.series.iter().flat_map(|series| series.points.iter().map(|point| point.x)),
            AxisOptions { include_zero: false, ..AxisOptions::default() },
        ).unwrap_or(AxisTicks { minimum: x_bounds.0, maximum: x_bounds.1, step: 1.0, values: vec![x_bounds.0,x_bounds.1] });
        if (x_axis.maximum-x_axis.minimum).abs() < f64::EPSILON { x_axis.minimum -= 1.0; x_axis.maximum += 1.0; }
        for series in &data.series {
            let index = data.series.iter().position(|candidate| candidate.name == series.name).unwrap_or(0);
            let color = PALETTE[index % PALETTE.len()];
            for point in &series.points {
                self.primitives.push(ChartPrimitive::Circle {
                    x: self.plot.map_x(point.x,x_axis.minimum,x_axis.maximum),
                    y: self.plot.map_y(point.y,axis.minimum,axis.maximum), radius: 4.0, color,
                });
            }
        }
    }

    fn build_pie(data: &ChartData, style: ChartStyle) -> Result<Self, ChartError> {
        let series = data.series.first().ok_or(ChartError::EmptyData)?;
        if series.points.iter().any(|point| point.y < 0.0) { return Err(ChartError::InvalidValue); }
        let total: f64 = series.points.iter().map(|point| point.y).sum();
        if !total.is_finite() || total <= 0.0 { return Err(ChartError::EmptyData); }
        let center = [style.width/2.0, style.height/2.0+12.0];
        let radius = style.height.min(style.width)*0.32;
        let mut scene = Self { width: style.width, height: style.height,
            plot: PlotRect { left:center[0]-radius, top:center[1]-radius, width:radius*2.0,height:radius*2.0 },
            primitives: Vec::new(), labels: Vec::new() };
        scene.primitives.push(ChartPrimitive::Text { x:center[0], y:12.0, value:data.title.clone(), size:18.0, color:[30,30,30,255] });
        let mut angle = -std::f64::consts::FRAC_PI_2;
        for (index, point) in series.points.iter().enumerate() {
            let next = angle + point.y / total * std::f64::consts::TAU;
            let mut polygon = vec![center];
            let steps = (((next-angle).abs()*radius as f64/4.0).ceil() as usize).clamp(2,128);
            for step in 0..=steps {
                let current = angle+(next-angle)*step as f64/steps as f64;
                polygon.push([center[0]+radius*current.cos() as f32,center[1]+radius*current.sin() as f32]);
            }
            scene.primitives.push(ChartPrimitive::Polygon { points:polygon, color:PALETTE[index%PALETTE.len()] });
            scene.labels.push(point.category.clone());
            angle=next;
        }
        Ok(scene)
    }

    fn build_legend(&mut self, data: &ChartData, style: ChartStyle) {
        let start = match style.legend {
            LegendPosition::Top => [20.0,34.0], LegendPosition::Bottom => [20.0,self.height-28.0],
            LegendPosition::Left => [8.0,56.0], LegendPosition::Right => [self.width-110.0,56.0],
            LegendPosition::None => return,
        };
        for (index, series) in data.series.iter().enumerate() {
            let x = start[0] + if matches!(style.legend,LegendPosition::Left|LegendPosition::Right) {0.0} else {index as f32*130.0};
            let y = start[1] + if matches!(style.legend,LegendPosition::Left|LegendPosition::Right) {index as f32*20.0} else {0.0};
            self.primitives.push(ChartPrimitive::Rect { x,y:y+3.0,width:10.0,height:10.0,color:PALETTE[index%PALETTE.len()] });
            self.primitives.push(ChartPrimitive::Text { x:x+15.0,y,value:series.name.clone(),size:10.0,color:[60,60,65,255] });
        }
    }

    pub fn paint(&self, painter: &egui::Painter, origin: egui::Pos2) {
        for primitive in &self.primitives {
            match primitive {
                ChartPrimitive::Line { from,to,width,color } => painter.line_segment(
                    [origin+egui::vec2(from[0],from[1]),origin+egui::vec2(to[0],to[1])],
                    egui::Stroke::new(*width,egui::Color32::from_rgba_unmultiplied(color[0],color[1],color[2],color[3]))),
                ChartPrimitive::Rect { x,y,width,height,color } => { painter.rect_filled(
                    egui::Rect::from_min_size(origin+egui::vec2(*x,*y),egui::vec2(*width,*height)),0.0,
                    egui::Color32::from_rgba_unmultiplied(color[0],color[1],color[2],color[3])); },
                ChartPrimitive::Circle { x,y,radius,color } => { painter.circle_filled(
                    origin+egui::pos2(*x,*y),*radius,
                    egui::Color32::from_rgba_unmultiplied(color[0],color[1],color[2],color[3])); },
                ChartPrimitive::Polygon { points,color } => {
                    let vertices=points.iter().map(|point|origin+egui::pos2(point[0],point[1])).collect::<Vec<_>>();
                    painter.add(egui::Shape::convex_polygon(vertices,
                        egui::Color32::from_rgba_unmultiplied(color[0],color[1],color[2],color[3]),egui::Stroke::NONE));
                }
                ChartPrimitive::Text { x,y,value,size,color } => { painter.text(
                    origin+egui::pos2(*x,*y),egui::Align2::LEFT_TOP,value,egui::FontId::proportional(*size),
                    egui::Color32::from_rgba_unmultiplied(color[0],color[1],color[2],color[3])); }
            }
        }
    }

    pub fn to_svg(&self) -> String {
        fn escape(value: &str) -> String {
            value.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;")
                .replace('"',"&quot;").replace('\'',"&apos;")
        }
        let mut svg=format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\"><rect width=\"100%\" height=\"100%\" fill=\"#fff\"/>",
            self.width,self.height,self.width,self.height);
        for primitive in &self.primitives {
            match primitive {
                ChartPrimitive::Line { from,to,width,color } => svg.push_str(&format!("<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{}\" stroke-width=\"{}\"/>",from[0],from[1],to[0],to[1],svg_color(*color),width)),
                ChartPrimitive::Rect { x,y,width,height,color } => svg.push_str(&format!("<rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" fill=\"{}\"/>",svg_color(*color))),
                ChartPrimitive::Circle { x,y,radius,color } => svg.push_str(&format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"{radius}\" fill=\"{}\"/>",svg_color(*color))),
                ChartPrimitive::Polygon { points,color } => {
                    let list=points.iter().map(|point|format!("{},{}",point[0],point[1])).collect::<Vec<_>>().join(" ");
                    svg.push_str(&format!("<polygon points=\"{list}\" fill=\"{}\"/>",svg_color(*color)));
                }
                ChartPrimitive::Text { x,y,value,size,color } => svg.push_str(&format!("<text x=\"{x}\" y=\"{}\" font-size=\"{size}\" fill=\"{}\">{}</text>",y+size,svg_color(*color),escape(value))),
            }
        }
        svg.push_str("</svg>");
        svg
    }
}
fn svg_color(color: [u8;4]) -> String { format!("rgba({},{},{},{})",color[0],color[1],color[2],color[3] as f32/255.0) }

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Worksheet {
        let mut sheet=Worksheet::new("Sales");
        for (row,label,value) in [(1,"Month","Sales"),(2,"Jan","10"),(3,"Feb","20"),(4,"Mar","15")] {
            sheet.set(&format!("A{row}"),CellInput::Text(label.into())).unwrap();
            if row==1 { sheet.set(&format!("B{row}"),CellInput::Text(value.into())).unwrap(); }
            else { sheet.set(&format!("B{row}"),CellInput::Number(value.parse().unwrap())).unwrap(); }
        }
        sheet
    }
    #[test] fn extracts_header_and_numeric_points() {
        let data=ChartData::from_worksheet(&sample(),&ChartRange{category_column:1,value_columns:vec![2],first_row:1,last_row:4,header_row:Some(1),x_value_column:None},ChartKind::Column,"Revenue").unwrap();
        assert_eq!(data.series[0].name,"Sales");
        assert_eq!(data.series[0].points.len(),3);
        assert_eq!(data.series[0].points[1].y,20.0);
    }
    #[test] fn skips_blank_values_without_inventing_zeroes() {
        let mut sheet=sample(); sheet.set("B3",CellInput::Blank).unwrap();
        let data=ChartData::from_worksheet(&sheet,&ChartRange{category_column:1,value_columns:vec![2],first_row:1,last_row:4,header_row:Some(1),x_value_column:None},ChartKind::Line,"").unwrap();
        assert_eq!(data.series[0].points.len(),2);
    }
    #[test] fn rejects_invalid_and_oversized_ranges() {
        assert_eq!(ChartRange{category_column:1,value_columns:vec![2],first_row:0,last_row:2,header_row:None,x_value_column:None}.validate(),Err(ChartError::InvalidRange));
        assert_eq!(ChartRange{category_column:1,value_columns:vec![2],first_row:1,last_row:MAX_CHART_POINTS as u32+2,header_row:None,x_value_column:None}.validate(),Err(ChartError::RangeLimit));
    }
    #[test] fn chart_range_rejects_duplicate_and_excessive_series() {
        let duplicate=ChartRange{category_column:1,value_columns:vec![2,2],first_row:1,last_row:2,header_row:None,x_value_column:None};
        assert_eq!(duplicate.validate(),Err(ChartError::InvalidRange));
        let many=ChartRange{category_column:1,value_columns:(2..=MAX_CHART_SERIES as u32+2).collect(),first_row:1,last_row:2,header_row:None,x_value_column:None};
        assert_eq!(many.validate(),Err(ChartError::InvalidRange));
    }
    #[test] fn calculates_nice_axis_ticks_for_positive_and_negative_data() {
        let axis=AxisTicks::calculate([-9.0,0.0,14.0],AxisOptions::default()).unwrap();
        assert!(axis.minimum<=-9.0); assert!(axis.maximum>=14.0);
        assert!(axis.step>0.0); assert!(axis.values.len()>=2);
    }
    #[test] fn constant_data_gets_a_nonzero_axis_span() {
        let axis=AxisTicks::calculate([5.0,5.0],AxisOptions{include_zero:false,..AxisOptions::default()}).unwrap();
        assert!(axis.maximum>axis.minimum);
    }
    #[test] fn logarithmic_axis_rejects_zero_and_negative_values() {
        assert_eq!(AxisTicks::calculate([0.0,10.0],AxisOptions{scale:AxisScale::Logarithmic,include_zero:false,..AxisOptions::default()}),Err(ChartError::UnsupportedScale));
    }
    #[test] fn logarithmic_axis_uses_power_ticks() {
        let axis=AxisTicks::calculate([1.0,1000.0],AxisOptions{scale:AxisScale::Logarithmic,include_zero:false,..AxisOptions::default()}).unwrap();
        assert_eq!(axis.values,vec![1.0,10.0,100.0,1000.0]);
    }
    #[test] fn scene_builds_bars_and_renders_svg() {
        let data=ChartData::from_worksheet(&sample(),&ChartRange{category_column:1,value_columns:vec![2],first_row:1,last_row:4,header_row:Some(1),x_value_column:None},ChartKind::Column,"Sales <2026>").unwrap();
        let scene=ChartScene::build(&data,ChartStyle::default()).unwrap();
        assert!(scene.primitives.iter().any(|primitive|matches!(primitive,ChartPrimitive::Rect{..})));
        let svg=scene.to_svg(); assert!(svg.contains("Sales &lt;2026&gt;")); assert!(svg.starts_with("<svg"));
    }
    #[test] fn pie_charts_reject_negative_values_and_render_slices() {
        let data=ChartData{kind:ChartKind::Pie,title:"Mix".into(),series:vec![ChartSeries{name:"Share".into(),points:vec![ChartPoint{category:"A".into(),x:1.0,y:2.0},ChartPoint{category:"B".into(),x:2.0,y:3.0}]}]};
        let scene=ChartScene::build(&data,ChartStyle::default()).unwrap();
        assert_eq!(scene.primitives.iter().filter(|item|matches!(item,ChartPrimitive::Polygon{..})).count(),2);
    }
    #[test] fn chart_style_rejects_unbounded_dimensions_and_gap() {
        assert_eq!(ChartStyle{width:f32::INFINITY,..ChartStyle::default()}.validate(),Err(ChartError::InvalidDimensions));
        assert_eq!(ChartStyle{bar_gap:0.99,..ChartStyle::default()}.validate(),Err(ChartError::InvalidDimensions));
    }
    #[test] fn scatter_requires_an_x_column_and_builds_points() {
        let data=ChartData::from_worksheet(&sample(),&ChartRange{category_column:1,value_columns:vec![2],first_row:2,last_row:4,header_row:None,x_value_column:Some(2)},ChartKind::Scatter,"").unwrap();
        assert_eq!(data.point_count(),3);
    }
    #[test] fn scene_validates_data_before_building_primitives() {
        let invalid=ChartData{kind:ChartKind::Pie,title:"bad".into(),series:vec![ChartSeries{name:"x".into(),points:vec![ChartPoint{category:"x".into(),x:0.0,y:-1.0}]}]};
        assert_eq!(ChartScene::build(&invalid,ChartStyle::default()),Err(ChartError::InvalidValue));
    }
}
