use super::expose::ExposeWindow;
use serde::Deserialize;
use std::ops::Range;

const MARGIN_X: i32 = 56;
const TOP: i32 = 74;
const BOTTOM: i32 = 44;
const GAP: i32 = 24;
const MAX_SCALE: f64 = 0.85;
const MIN_SCALE: f64 = 0.02;
const MAX_ROWS: usize = 4;
const ROW_EPSILON: i32 = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExposeSlot {
    pub address: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Deserialize)]
#[serde(default)]
struct Monitor {
    width: i32,
    height: i32,
    scale: f64,
    transform: i32,
    focused: bool,
}

impl Default for Monitor {
    fn default() -> Self {
        Self {
            width: 0,
            height: 0,
            scale: 1.0,
            transform: 0,
            focused: false,
        }
    }
}

pub fn parse_monitor_logical_size(monitors_json: &str) -> (i32, i32) {
    const FALLBACK: (i32, i32) = (1920, 1080);
    let monitors = serde_json::from_str::<Vec<Monitor>>(monitors_json).unwrap_or_default();
    let Some(monitor) = monitors
        .iter()
        .find(|monitor| monitor.focused)
        .or(monitors.first())
    else {
        return FALLBACK;
    };
    if monitor.width <= 0 || monitor.height <= 0 {
        return FALLBACK;
    }
    let scale = if monitor.scale.is_finite() && monitor.scale > 0.0 {
        monitor.scale
    } else {
        1.0
    };
    let width = ((f64::from(monitor.width) / scale).round() as i32).max(1);
    let height = ((f64::from(monitor.height) / scale).round() as i32).max(1);
    if matches!(monitor.transform, 1 | 3 | 5 | 7) {
        (height, width)
    } else {
        (width, height)
    }
}

fn real_size(window: &ExposeWindow) -> (f64, f64) {
    if window.width <= 0 || window.height <= 0 {
        (960.0, 640.0)
    } else {
        (f64::from(window.width), f64::from(window.height))
    }
}

/// Splits `sizes` into `rows` contiguous groups with balanced total width.
fn partition(sizes: &[(f64, f64)], rows: usize) -> Vec<Range<usize>> {
    let mut ranges = Vec::with_capacity(rows);
    let mut start = 0;
    let mut remaining: f64 = sizes.iter().map(|size| size.0).sum();
    for row in 0..rows {
        let rows_left = rows - row;
        let target = remaining / rows_left as f64;
        let last_end = sizes.len() + 1 - rows_left;
        let mut end = start + 1;
        let mut width = sizes[start].0;
        while end < last_end && width + sizes[end].0 / 2.0 <= target {
            width += sizes[end].0;
            end += 1;
        }
        if rows_left == 1 {
            end = sizes.len();
        }
        remaining -= sizes[start..end].iter().map(|size| size.0).sum::<f64>();
        ranges.push(start..end);
        start = end;
    }
    ranges
}

fn fit_scale(sizes: &[(f64, f64)], rows: &[Range<usize>], area: (i32, i32)) -> f64 {
    let mut scale = MAX_SCALE;
    let mut height_sum = 0.0;
    for range in rows {
        let gaps = f64::from(GAP) * (range.len() as f64 - 1.0);
        let width_sum: f64 = sizes[range.clone()].iter().map(|size| size.0).sum();
        scale = scale.min((f64::from(area.0) - gaps) / width_sum);
        height_sum += sizes[range.clone()]
            .iter()
            .map(|size| size.1)
            .fold(0.0, f64::max);
    }
    let gaps = f64::from(GAP) * (rows.len() as f64 - 1.0);
    scale
        .min((f64::from(area.1) - gaps) / height_sum)
        .max(MIN_SCALE)
}

pub fn compute_gnome_layout(windows: &[ExposeWindow], mon_w: i32, mon_h: i32) -> Vec<ExposeSlot> {
    if windows.is_empty() {
        return Vec::new();
    }
    let area = ((mon_w - 2 * MARGIN_X).max(1), (mon_h - TOP - BOTTOM).max(1));
    let sizes: Vec<_> = windows.iter().map(real_size).collect();
    let mut best: Option<(f64, Vec<Range<usize>>)> = None;
    for rows in 1..=windows.len().min(MAX_ROWS) {
        let ranges = partition(&sizes, rows);
        let scale = fit_scale(&sizes, &ranges, area);
        if best.as_ref().is_none_or(|(top, _)| scale > top + 1e-9) {
            best = Some((scale, ranges));
        }
    }
    let Some((scale, ranges)) = best else {
        return Vec::new();
    };
    let dims = |index: usize| {
        let (w, h) = sizes[index];
        (
            ((w * scale).round() as i32).max(1),
            ((h * scale).round() as i32).max(1),
        )
    };
    let row_heights: Vec<i32> = ranges
        .iter()
        .map(|range| range.clone().map(|i| dims(i).1).max().unwrap_or(0))
        .collect();
    let stack_h = row_heights.iter().sum::<i32>() + GAP * (ranges.len() as i32 - 1);
    let mut y = TOP + (area.1 - stack_h) / 2;
    let mut slots = Vec::with_capacity(windows.len());
    for (range, row_h) in ranges.iter().zip(&row_heights) {
        let row_w = range.clone().map(|i| dims(i).0).sum::<i32>() + GAP * (range.len() as i32 - 1);
        let mut x = MARGIN_X + (area.0 - row_w) / 2;
        for index in range.clone() {
            let (width, height) = dims(index);
            slots.push(ExposeSlot {
                address: windows[index].address.clone(),
                x,
                y: y + (row_h - height) / 2,
                width,
                height,
            });
            x += width + GAP;
        }
        y += row_h + GAP;
    }
    slots
}

pub fn slot_next_index(slots: &[ExposeSlot], current: usize, dx: i32, dy: i32) -> usize {
    if slots.is_empty() {
        return 0;
    }
    let current = current.min(slots.len() - 1);
    let center = |slot: &ExposeSlot| (slot.x + slot.width / 2, slot.y + slot.height / 2);
    let (cx, cy) = center(&slots[current]);
    let others = || {
        slots
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != current)
            .map(|(index, slot)| (index, center(slot).0 - cx, center(slot).1 - cy))
    };
    let next = if dy != 0 {
        let rows: Vec<_> = others()
            .filter(|(_, _, row)| row * dy.signum() > ROW_EPSILON)
            .collect();
        let nearest = rows.iter().map(|(_, _, row)| row.abs()).min().unwrap_or(0);
        rows.iter()
            .filter(|(_, _, row)| row.abs() - nearest <= ROW_EPSILON)
            .min_by_key(|(_, col, _)| col.abs())
            .map(|(index, _, _)| *index)
    } else if dx != 0 {
        others()
            .filter(|(_, col, row)| col * dx.signum() > 0 && row.abs() <= ROW_EPSILON)
            .min_by_key(|(_, col, _)| col.abs())
            .map(|(index, _, _)| index)
    } else {
        None
    };
    next.unwrap_or(current)
}
