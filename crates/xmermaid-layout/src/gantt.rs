use crate::{
    flowchart::{label_size, wrap_label},
    types::{Bounds, Dimensions, GanttDateTick, GanttTimelineLayout, GanttVerticalMarker, LayoutConfig, LayoutNode, LayoutResult, NodeShape, Point},
};
use xmermaid_parser::ast::NodeStyle;
use xmermaid_parser::ast::{GanttAst, GanttTask, GanttTaskState};
use xmermaid_parser::{gantt_validation::{validate_gantt, GanttSchedule, DAY_MS}, Label};

const DAY_WIDTH: f64 = 40.0;
const ROW_HEIGHT: f64 = 70.0;
const TASK_HEIGHT: f64 = 36.0;
const TITLE_HEIGHT: f64 = 42.0;

/// Fill colors for Gantt task states, kept as six-digit hex values so the
/// renderer applies them through the safe node-style path.
fn state_fill(state: GanttTaskState, milestone: bool) -> Option<&'static str> {
    if milestone {
        return Some("#fbbf24");
    }
    match state {
        GanttTaskState::Todo => None,
        GanttTaskState::Done => Some("#a3a3a3"),
        GanttTaskState::Active => Some("#60a5fa"),
        GanttTaskState::Crit => Some("#f87171"),
    }
}

pub fn layout(gantt: &GanttAst, config: &LayoutConfig) -> LayoutResult {
    let empty;
    let (gantt, schedule) = match validate_gantt(gantt) {
        Ok(GanttSchedule::Unix(intervals) | GanttSchedule::Clock(intervals)) => {
            let origin = intervals.iter().map(|&(start, _)| start).min().unwrap_or(0);
            let schedule: Vec<_> = intervals.iter().map(|&(start, end)| ScheduleSlot {
                start: (start - origin) as f64,
                length: (end - start) as f64,
            }).collect();
            let format = gantt.clock_axis_format.as_deref().or(gantt.unix_axis_format.as_deref()).unwrap_or_default();
            return layout_timeline(gantt, config, &schedule, 0.0, format, Some(origin), gantt.clock_axis_format.is_some());
        }
        Ok(GanttSchedule::Civil(intervals)) => {
            (gantt, intervals.into_iter().map(|(start, length)| ScheduleSlot { start, length }).collect())
        }
        // A typed consumer can construct an invalid AST; do not fabricate time.
        Err(_) => {
            empty = GanttAst { title: Label::default(), tasks: Vec::new(), excludes: Vec::new(), civil_axis_format: None, unix_axis_format: None, clock_axis_format: None, weekend_start: None };
            (&empty, Vec::new())
        }
    };
    let first_day = schedule.iter().map(|slot| slot.start).fold(f64::INFINITY, f64::min);
    let first_day = if first_day.is_finite() { first_day } else { 0.0 };
    if let Some(axis_format) = &gantt.civil_axis_format {
        return layout_timeline(gantt, config, &schedule, first_day, axis_format, None, false);
    }
    if gantt.tasks.iter().any(|task| task.vertical_marker) {
        return layout_timeline(gantt, config, &schedule, first_day, "%Y-%m-%d", None, false);
    }

    // A multi-line title (from a sanitized `<br/>`) needs one band per line;
    // single-line titles keep the historical fixed height.
    let title_lines = if gantt.title.is_empty() { 0 } else { gantt.title.split('\n').count().max(1) };
    let title_offset = title_lines as f64 * TITLE_HEIGHT;
    let mut width: f64 = config.padding * 2.0;
    let nodes = gantt.tasks.iter().enumerate().map(|(index, task)| {
        let label = if task.section.is_empty() { task.label.clone() } else { Label::join(&[task.section.clone(), task.label.clone()], " · ") };
        let label_lines: Vec<String> = label.split('\n').map(ToString::to_string).collect();
        let (label_width, _) = label_size(&label_lines, 14.0, 18.0, 28.0, 20.0);
        let length = schedule[index].length;
        let task_width = if task.milestone {
            TASK_HEIGHT
        } else {
            (length * DAY_WIDTH).max(80.0).max(label_width)
        };
        let start_offset = schedule[index].start;
        let x = config.padding + (start_offset - first_day) * DAY_WIDTH + task_width / 2.0;
        let y = config.padding + title_offset + index as f64 * ROW_HEIGHT + TASK_HEIGHT / 2.0;
        // A milestone's duration stays zero and its diamond stays compact.
        // The caption is painted beside it rather than across its center.
        let caption = if task.milestone { label_width + 10.0 } else { 0.0 };
        width = width.max(x + task_width / 2.0 + caption + config.padding);
        let shape = if task.milestone { NodeShape::Diamond } else { NodeShape::RoundedRect };
        let style = state_fill(task.state, task.milestone).map(|fill| NodeStyle {
            fill: Some(fill.to_string()),
            ..NodeStyle::default()
        });
        LayoutNode {
           hidden: false,
            id: format!("gantt-{}", index),
            center: Point { x, y },
            bounds: Bounds::from_center(Point { x, y }, task_width, TASK_HEIGHT),
            shape,
            label: label.clone(),
            label_lines,
            style,
            icon: None, usecase: None,
        }
    }).collect();

    // The renderer draws `pie_title` as the generic chart title for non-pie
    // layouts; gantt is the family that uses it today.
    LayoutResult { gantt_timeline: None, pie_show_data: false, pie_title: if gantt.title.is_empty() { None } else { Some(gantt.title.clone()) }, subgraph_boxes: Vec::new(),
        nodes,
        edges: vec![],
        dimensions: Dimensions {
            width,
            height: config.padding * 2.0 + title_offset + gantt.tasks.len() as f64 * ROW_HEIGHT,
        },
        pie_slices: vec![],
        xy_chart: None,
        sankey: None,
        quadrant_chart: None,
        block_diagram: None,
        kanban_board: None, treemap: None, radar: None, packet: None, venn: None, swimlanes: None, sequence: None, ishikawa: None, wardley: None, git_graph: None, directory_tree: None, railroad: None, cynefin: None,
    }
}

/// Captions have their own column and never set temporal width.
fn layout_timeline(
    gantt: &GanttAst, config: &LayoutConfig, schedule: &[ScheduleSlot],
    first_day: f64, axis_format: &str, precise_origin: Option<i64>, clock: bool,
) -> LayoutResult {
    const MAX_PLOT_WIDTH: f64 = 660.0;
    const TICK_SPACING: f64 = 80.0;
    const BAR_HEIGHT: f64 = 22.0;
    const LABEL_GAP: f64 = 24.0;

    let mut result_rows = Vec::with_capacity(gantt.tasks.len());
    let mut marker_rows = Vec::new();
    let mut label_width: f64 = 0.0;
    let mut last_day = first_day;
    for (task, slot) in gantt.tasks.iter().zip(schedule) {
        let label = if task.section.is_empty() {
            task.label.clone()
        } else {
            Label::join(&[task.section.clone(), task.label.clone()], " · ")
        };
        if task.vertical_marker {
            last_day = last_day.max(slot.start + slot.length);
            marker_rows.push((task, label, slot.start));
            continue;
        }
        let lines = wrap_label(label.as_str());
        let proportional_width = label_size(&lines, 15.0, 18.0, 0.0, 0.0).0;
        let mono_width = lines.iter().map(|line| {
            line.chars().map(|c| if c.is_ascii() { 7.5 } else { 12.5 }).sum::<f64>()
        }).fold(0.0, f64::max);
        label_width = label_width.max(proportional_width.max(mono_width));
        let start = if clock && task.milestone { slot.start + slot.length / 2.0 } else { slot.start };
        let duration = if task.milestone { 0.0 } else { slot.length };
        // A clock milestone is drawn at the interval midpoint; following
        // tasks still start at the scheduled finish.
        last_day = last_day.max(if clock { slot.start + slot.length } else { start + duration });
        result_rows.push((task, label, lines, start, duration));
    }
    let zero = first_day.floor();
    let span = if precise_origin.is_some() {
        (last_day - zero).max(1.0)
    } else {
        (last_day - zero).ceil().max(3.0)
    };
    let width_limit = MAX_PLOT_WIDTH / span;
    let scale = if precise_origin.is_some() { width_limit } else { DAY_WIDTH.min(width_limit) };
    let padding = config.padding.max(40.0);
    let label_x = padding;
    let title_bands = gantt.title.lines().count() as f64;
    let body_top = padding + title_bands * TITLE_HEIGHT + 20.0;
    let plot_width = span * scale;
    let plot_x = padding + label_width + LABEL_GAP;
    let mut y = body_top;
    let nodes = result_rows.into_iter().map(|(task, label, lines, start, duration)| {
        let row_height = (lines.len() as f64 * 18.0 + 18.0).max(48.0);
        let height = if task.milestone { 13.0 } else { BAR_HEIGHT };
        let width = if task.milestone { height } else { duration * scale };
        let x = plot_x + (start - zero) * scale + if task.milestone { 0.0 } else { width / 2.0 };
        let center = Point { x, y: y + row_height / 2.0 };
        y += row_height;
        LayoutNode {
            id: task.id.clone(),
            hidden: false,
            center,
            bounds: Bounds::from_center(center, width, height),
            shape: if task.milestone { NodeShape::Diamond } else { NodeShape::RoundedRect },
            label,
            label_lines: lines,
            style: state_fill(task.state, task.milestone).map(|fill| NodeStyle { fill: Some(fill.to_owned()), ..NodeStyle::default() }),
            icon: None, usecase: None,
        }
    }).collect();
    let (ticks, axis_format) = if let Some(origin) = precise_origin {
        let minimum = (130.0 / scale).ceil().max(1.0);
        let step = if clock {
            const CLOCK_STEPS: [i64; 26] = [1, 2, 5, 10, 20, 50, 100, 200, 500,
                1000, 2000, 5000, 10_000, 15_000, 30_000, 60_000, 120_000,
                300_000, 600_000, 900_000, 1_800_000, 3_600_000, 7_200_000,
                10_800_000, 21_600_000, 43_200_000];
            CLOCK_STEPS.into_iter().find(|&ms| ms as f64 >= minimum).unwrap_or(DAY_MS)
        } else {
            let unit = 10.0_f64.powf(minimum.log10().floor());
            [unit, 2.0 * unit, 5.0 * unit, 10.0 * unit].into_iter()
                .find(|&candidate| candidate >= minimum).unwrap_or(minimum) as i64
        };
        let format = if axis_format.is_empty() {
            if clock {
                if step < 1000 { "%H:%M:%S.%L" }
                else if step < 60_000 { "%H:%M:%S" }
                else { "%H:%M" }
            } else if step < 1000 { "%Q" } else { "%s" }
        } else { axis_format };
        let aligned_offset = (-origin).rem_euclid(step);
        let ticks = (0..=10).map(|i| aligned_offset + i * step).take_while(|&offset| offset as f64 <= span)
            .map(|offset| {
                let instant = origin + offset;
                GanttDateTick {
                    x: plot_x + offset as f64 * scale,
                    day: instant as f64 / DAY_MS as f64,
                    unix_ms: (!clock).then_some(instant),
                    clock_ms: clock.then_some(instant),
                }
            }).collect();
        (ticks, format)
    } else {
        let minimum_step = (TICK_SPACING / scale).ceil();
        let step = [1.0, 2.0, 3.0, 7.0, 14.0, 28.0, 56.0, 91.0, 182.0, 365.0, 730.0, 1460.0, 3650.0]
            .into_iter().find(|v| *v >= minimum_step).unwrap_or(minimum_step);
        let ticks = (0..=10).map(|i| i as f64 * step).take_while(|offset| *offset <= span)
            .map(|offset| GanttDateTick { x: plot_x + offset * scale, day: zero + offset, unix_ms: None, clock_ms: None }).collect();
        (ticks, axis_format)
    };
    if y == body_top && !marker_rows.is_empty() { y += 36.0; }
    let plot = Bounds { x: plot_x, y: body_top, width: plot_width, height: y - body_top };
    let width = plot_x + plot_width + padding;
    let (vertical_markers, bottom) = layout_vertical_markers(
        marker_rows, &plot, width, zero, scale, precise_origin, clock,
    );
    LayoutResult {
        gantt_timeline: Some(GanttTimelineLayout { plot, label_x, axis_format: axis_format.to_owned(), ticks, vertical_markers }),
        nodes, edges: Vec::new(), subgraph_boxes: Vec::new(),
        pie_show_data: false, pie_title: (!gantt.title.is_empty()).then(|| gantt.title.clone()), pie_slices: Vec::new(),
        dimensions: Dimensions { width, height: bottom + padding },
        xy_chart: None, sankey: None, quadrant_chart: None, block_diagram: None, kanban_board: None,
        treemap: None, radar: None, packet: None, venn: None, swimlanes: None, sequence: None,
        ishikawa: None, wardley: None, git_graph: None, directory_tree: None, railroad: None, cynefin: None,
    }
}

fn layout_vertical_markers(
    rows: Vec<(&GanttTask, Label, f64)>,
    plot: &Bounds, view_width: f64, zero: f64, scale: f64, origin: Option<i64>, clock: bool,
) -> (Vec<GanttVerticalMarker>, f64) {
    const GAP: f64 = 12.0;
    const LINE_HEIGHT: f64 = 16.0;
    const TIME_WIDTH: f64 = 160.0;
    // Keep labels within the current SVG, without changing plot scale.
    let max_label = (view_width - 2.0 * GAP).min(310.0).max(TIME_WIDTH);
    let mut candidates = Vec::with_capacity(rows.len());
    for (task, label, start) in rows {
        let mut lines = Vec::new();
        let mut width: f64 = TIME_WIDTH;
        for row in wrap_label(label.as_str()) {
            let mut line = String::new();
            let mut line_width = 0.0;
            for ch in row.chars() {
                let advance = if ch.is_ascii() { 8.0 } else { 14.0 };
                if line_width + advance > max_label {
                    width = width.max(line_width);
                    lines.push(std::mem::take(&mut line));
                    line_width = 0.0;
                }
                line.push(ch);
                line_width += advance;
            }
            lines.push(line);
            width = width.max(line_width);
        }
        let x = plot.x + (start - zero) * scale;
        let center = x.clamp(GAP + width / 2.0, view_width - GAP - width / 2.0);
        let moment_ms = match origin {
            Some(origin) => origin + start.round() as i64,
            None => (start * DAY_MS as f64).round() as i64,
        };
        candidates.push((center - width / 2.0, width, GanttVerticalMarker {
            id: task.id.clone(), label, label_lines: lines, x, label_x: center, label_y: 0.0,
            moment_ms, clock, color: state_fill(task.state, false).map(str::to_owned),
        }));
    }
    // Sort by the label's interval only; the exact time coordinate is never moved.
    let mut ordered: Vec<_> = (0..candidates.len()).collect();
    ordered.sort_by(|&a, &b| candidates[a].0.total_cmp(&candidates[b].0));
    let mut lanes: Vec<(f64, usize)> = Vec::new();
    let mut assigned = vec![0; candidates.len()];
    for i in ordered {
        let (left, width, marker) = &candidates[i];
        let lane = lanes.iter().position(|(right, _)| left >= &(right + GAP)).unwrap_or(lanes.len());
        let lines = marker.label_lines.len();
        if lane == lanes.len() { lanes.push((left + width, lines)); }
        else {
            lanes[lane].0 = left + width;
            lanes[lane].1 = lanes[lane].1.max(lines);
        }
        assigned[i] = lane;
    }
    let plot_bottom = plot.y + plot.height;
    let mut bottom = plot_bottom;
    let mut baselines = Vec::with_capacity(lanes.len());
    if !lanes.is_empty() {
        bottom += 22.0;
        for (_, lines) in lanes {
            baselines.push(bottom);
            bottom += LINE_HEIGHT * (lines as f64 + 1.0) + 8.0;
        }
    }
    let markers = candidates.into_iter().enumerate().map(|(i, (_, _, mut marker))| {
        marker.label_y = baselines[assigned[i]];
        marker
    }).collect();
    (markers, bottom)
}

#[derive(Clone, Copy, Default)]
struct ScheduleSlot {
    start: f64,
    length: f64,
}
