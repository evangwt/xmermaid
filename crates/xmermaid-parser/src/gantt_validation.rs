use std::collections::{HashMap, HashSet, VecDeque};

use crate::{gantt_dates::epoch_days_to_iso_date, GanttAst, GanttExclusion, GanttStart, GanttTask, GanttWeekendStart, ParseError};

pub enum GanttSchedule {
    /// (start day, elapsed days)
    Civil(Vec<(f64, f64)>),
    /// (start timestamp, end timestamp)
    Unix(Vec<(i64, i64)>),
    /// (start time, end time) in milliseconds after the diagram's midnight.
    Clock(Vec<(i64, i64)>),
}

#[derive(Default)]
struct Dependencies {
    after: Vec<usize>,
    until: Vec<usize>,
}

struct EventGraph {
    tasks: Vec<Dependencies>,
    order: Vec<usize>,
}

struct WorkingCalendar {
    weekdays: u8,
    dates: HashSet<i64>,
}

impl WorkingCalendar {
    fn excludes(&self, day: i64) -> bool {
        // 1970-01-01 was a Thursday; indices are Monday-based.
        self.weekdays & (1 << ((day.rem_euclid(7) + 3) % 7)) != 0
            || self.dates.contains(&day)
    }

    fn is_empty(&self) -> bool { self.weekdays == 0 && self.dates.is_empty() }
}

struct Validated {
    graph: EventGraph,
    calendar: WorkingCalendar,
}

pub const DAY_MS: i64 = 86_400_000;
const MIN_UNIX_MS: i64 = -62_167_219_200_000;
const END_UNIX_MS: i64 = 253_402_300_800_000;

pub(crate) fn valid_unix_ms(ms: i64) -> bool {
    // Midnight UTC of 0000-01-01 through (excluding) 10000-01-01.
    (MIN_UNIX_MS..END_UNIX_MS).contains(&ms)
}

pub(crate) fn valid_civil_date(year: u32, month: u32, day: u32) -> bool {
    let limit = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 28 + u32::from(year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)),
        _ => return false,
    };
    (1..=limit).contains(&day)
}

fn valid_iso(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-'
        || !b[..4].iter().chain(&b[5..7]).chain(&b[8..]).all(u8::is_ascii_digit)
    {
        return false;
    }
    let to_number = |bytes: &[u8]| bytes.iter().fold(0, |n, digit| n * 10 + (digit - b'0') as u32);
    valid_civil_date(to_number(&b[..4]), to_number(&b[5..7]), to_number(&b[8..]))
}

/// Check source and typed AST before rendering. Ordinary civil charts
/// need only structural validation until their layout is requested.
pub fn validate_gantt_source(gantt: &GanttAst) -> Result<(), ParseError> {
    let validated = validate_structure(gantt)?;
    if gantt.unix_axis_format.is_some() || gantt.clock_axis_format.is_some()
        || gantt.tasks.iter().any(|task| task.until_task_ids.is_some() || task.vertical_marker) {
        resolve_schedule(gantt, &validated)?;
    }
    Ok(())
}

/// Schedule in the same resolver used to diagnose bad endpoints in source.
pub fn validate_gantt(gantt: &GanttAst) -> Result<GanttSchedule, ParseError> {
    resolve_schedule(gantt, &validate_structure(gantt)?)
}

/// Explicit IDs take priority over legacy display-label references.
fn validate_structure(gantt: &GanttAst) -> Result<Validated, ParseError> {
    let err = ParseError::UnexpectedToken;
    let mut excluded_weekdays = 0;
    let mut excluded_dates = HashSet::new();
    let weekend_start = match gantt.weekend_start {
        Some(GanttWeekendStart::Friday) => 4,
        Some(GanttWeekendStart::Saturday) | None => 5,
    };
    for exclusion in &gantt.excludes {
        match exclusion {
            GanttExclusion::Weekend => excluded_weekdays |= 0b11 << weekend_start,
            GanttExclusion::Weekday { index } if *index < 7 => excluded_weekdays |= 1 << index,
            GanttExclusion::Date { date } if valid_iso(date) => { excluded_dates.insert(date_key(date)); },
            _ => return Err(err("Invalid Gantt exclusion date or weekday".to_owned())),
        }
    }
    if excluded_weekdays == 0x7f && gantt.tasks.iter().any(|task| !task.milestone && task.duration_days > 0.0) {
        return Err(err("Gantt exclusions leave no working weekdays".to_owned()));
    }

    let mut ids = HashMap::with_capacity(gantt.tasks.len());
    let mut labels = HashMap::with_capacity(gantt.tasks.len());
    for (i, task) in gantt.tasks.iter().enumerate() {
        if task.vertical_marker && task.milestone {
            return Err(err("Gantt entry cannot be both a vertical marker and a milestone".to_owned()));
        }
        if ids.insert(task.id.as_str(), i).is_some() {
            return Err(err(format!("Duplicate Gantt task ID: {}", task.id)));
        }
        labels.entry(task.label.as_str()).and_modify(|other| *other = None).or_insert(Some(i));
        if task.end_date.as_deref().is_some_and(|date| !valid_iso(date)) {
            return Err(err(format!("Invalid Gantt task end date: {}", task.id)));
        }
    }

    let mut tasks = Vec::with_capacity(gantt.tasks.len());
    let mut needs = vec![0; gantt.tasks.len() * 2];
    let mut later = vec![Vec::new(); needs.len()];
    let mut connect = |source: usize, target: usize| {
        needs[target] += 1;
        later[source].push(target);
    };
    for (i, task) in gantt.tasks.iter().enumerate() {
        let after = match &task.start {
            GanttStart::Date { date } => {
                if !valid_iso(date) { return Err(err(format!("Invalid Gantt task start date: {}", task.id))); }
                Vec::new()
            }
            GanttStart::Clock { millis } => {
                if !(0..DAY_MS).contains(millis) {
                    return Err(err(format!("Invalid Gantt clock time: {}", task.id)));
                }
                Vec::new()
            }
            GanttStart::Previous => vec![i.checked_sub(1)
                .ok_or_else(|| err("The first Gantt task needs an explicit start date or dependency".to_owned()))?],
            GanttStart::After { task_ids } => {
                if task_ids.is_empty() { return Err(err("Gantt after requires a task ID".to_owned())); }
                task_ids.iter().map(|key| {
                    let key = key.trim();
                    if let Some(&other) = ids.get(key) { return Ok(other); }
                    match labels.get(key) {
                        Some(Some(other)) => Ok(*other),
                        Some(None) => Err(err(format!("Ambiguous Gantt dependency: {key}"))),
                        None => Err(err(format!("Unknown Gantt dependency: {key}"))),
                    }
                }).collect::<Result<Vec<_>, _>>()?
            }
        };
        let until = match &task.until_task_ids {
            None => Vec::new(),
            Some(refs) => {
                if refs.is_empty() { return Err(err("Gantt until requires a task ID".to_owned())); }
                if task.end_date.is_some() || task.unix_end_ms.is_some() || task.clock_end_ms.is_some() || task.duration_days != 0.0 || task.milestone {
                    return Err(err(format!("Gantt until must be the only finish anchor of a task: {}", task.id)));
                }
                refs.iter().map(|key| match ids.get(key.as_str()) {
                    Some(&source) if source == i => Err(err(format!("Gantt until references its own start: {}", task.id))),
                    Some(&source) => Ok(source),
                    None => Err(err(format!("Unknown Gantt until dependency: {key}"))),
                }).collect::<Result<Vec<_>, _>>()?
            }
        };
        // An even event starts the task, an odd one finishes it. `after`
        // needs another finish, while `until` only needs another start.
        connect(i * 2, i * 2 + 1);
        for &from in &after { connect(from * 2 + 1, i * 2); }
        for &from in &until { connect(from * 2, i * 2 + 1); }
        tasks.push(Dependencies { after, until });
    }
    let mut ready: VecDeque<_> = needs.iter().enumerate()
        .filter_map(|(i, &n)| (n == 0).then_some(i)).collect();
    let mut order = Vec::with_capacity(needs.len());
    while let Some(event) = ready.pop_front() {
        order.push(event);
        for &next in &later[event] {
            needs[next] -= 1;
            if needs[next] == 0 { ready.push_back(next); }
        }
    }
    if order.len() != needs.len() { return Err(err("Cyclic Gantt dependencies".to_owned())); }
    let graph = EventGraph { tasks, order };
    if [gantt.civil_axis_format.is_some(), gantt.unix_axis_format.is_some(), gantt.clock_axis_format.is_some()]
        .into_iter().filter(|&enabled| enabled).count() > 1
        || gantt.unix_axis_format.is_none() && gantt.tasks.iter().any(|t| t.unix_start_ms.is_some() || t.unix_end_ms.is_some())
        || gantt.clock_axis_format.is_none() && gantt.tasks.iter().any(|t| t.clock_end_ms.is_some() || matches!(&t.start, GanttStart::Clock { .. }))
    {
        return Err(err("Gantt cannot mix calendar dates with Unix timestamps or clock times".to_owned()));
    }
    Ok(Validated { graph, calendar: WorkingCalendar { weekdays: excluded_weekdays, dates: excluded_dates } })
}

fn resolve_schedule(gantt: &GanttAst, validated: &Validated) -> Result<GanttSchedule, ParseError> {
    let Validated { graph, calendar } = validated;
    if gantt.clock_axis_format.is_some() {
        if !calendar.is_empty() {
            return Err(ParseError::UnexpectedToken("Gantt calendar dates are required for working-day exclusions".to_owned()));
        }
        resolve_clock_slots(gantt, graph).map(GanttSchedule::Clock)
    } else if gantt.unix_axis_format.is_some() {
        resolve_unix_slots(gantt, graph, calendar).map(GanttSchedule::Unix)
    } else {
        resolve_civil_slots(gantt, graph, calendar).map(GanttSchedule::Civil)
    }
}

fn reverse_time(task: &GanttTask) -> ParseError {
    ParseError::UnexpectedToken(format!("Gantt task ends before its start: {}", task.id))
}

fn resolve_clock_slots(gantt: &GanttAst, graph: &EventGraph) -> Result<Vec<(i64, i64)>, ParseError> {
    let mut slots = vec![(0_i64, 0_i64); gantt.tasks.len()];
    for &event in &graph.order {
        let i = event / 2;
        let task = &gantt.tasks[i];
        let deps = &graph.tasks[i];
        let invalid = || ParseError::UnexpectedToken(format!("Invalid Gantt clock time: {}", task.id));
        let one_day = || ParseError::UnexpectedToken(format!("Gantt clock tasks must stay within one day: {}", task.id));
        if event % 2 == 0 {
            slots[i].0 = match &task.start {
                GanttStart::Clock { millis } => *millis,
                GanttStart::Previous | GanttStart::After { .. } =>
                    deps.after.iter().map(|&from| slots[from].1).max().ok_or_else(invalid)?,
                GanttStart::Date { .. } => return Err(invalid()),
            };
            continue;
        }
        let start = slots[i].0;
        let end = if task.end_date.is_some() {
            return Err(invalid());
        } else if let Some(end) = task.clock_end_ms {
            if task.duration_days != 0.0 { return Err(invalid()); }
            end
        } else if let Some(end) = deps.until.iter().map(|&from| slots[from].0).min() {
            end
        } else {
            let duration = (task.duration_days * DAY_MS as f64).round();
            if !duration.is_finite() || task.duration_days < 0.0
                || (task.duration_days > 0.0 && duration == 0.0) { return Err(invalid()); }
            if duration >= DAY_MS as f64 { return Err(one_day()); }
            start + duration as i64
        };
        if !(0..DAY_MS).contains(&end) { return Err(one_day()); }
        if end < start { return Err(reverse_time(task)); }
        slots[i].1 = end;
    }
    Ok(slots)
}

fn resolve_unix_slots(
    gantt: &GanttAst,
    graph: &EventGraph,
    calendar: &WorkingCalendar,
) -> Result<Vec<(i64, i64)>, ParseError> {
    let valid_projection = |instant: i64, date: &str| valid_unix_ms(instant)
        && epoch_days_to_iso_date(instant.div_euclid(DAY_MS)) == date;
    let has_exclusions = !calendar.is_empty();
    let working_week_ms = (7 - calendar.weekdays.count_ones() as i64) * DAY_MS;
    let mut slots = vec![(0_i64, 0_i64); gantt.tasks.len()];
    for &event in &graph.order {
        let i = event / 2;
        let task = &gantt.tasks[i];
        let deps = &graph.tasks[i];
        let bad_time = || ParseError::UnexpectedToken(format!("Invalid Unix Gantt time: {}", task.id));
        if event % 2 == 0 {
            let start = match (&task.start, task.unix_start_ms) {
                (GanttStart::Date { date }, Some(ms)) if valid_projection(ms, date) => ms,
                (GanttStart::Previous | GanttStart::After { .. }, None) =>
                    deps.after.iter().map(|&index| slots[index].1).max().ok_or_else(bad_time)?,
                _ => return Err(bad_time()),
            };
            let mut start = start;
            if has_exclusions && !task.milestone && task.duration_days > 0.0
                && !matches!(&task.start, GanttStart::Date { .. })
            {
                while calendar.excludes(start.div_euclid(DAY_MS)) {
                    start = (start.div_euclid(DAY_MS) + 1) * DAY_MS;
                    if !valid_unix_ms(start) { return Err(bad_time()); }
                }
            }
            slots[i].0 = start;
            continue;
        }
        let start = slots[i].0;
        let end = match (task.end_date.as_deref(), task.unix_end_ms) {
            (Some(date), Some(ms)) if valid_projection(ms, date) => ms,
            (None, None) if !deps.until.is_empty() => deps.until.iter()
                .map(|&index| slots[index].0).min().ok_or_else(bad_time)?,
            (None, None) => {
                let ms = (task.duration_days * DAY_MS as f64).round();
                if !ms.is_finite() || ms < 0.0 || ms > (END_UNIX_MS - MIN_UNIX_MS) as f64
                    || (task.duration_days > 0.0 && ms == 0.0)
                {
                    return Err(bad_time());
                }
                let mut remaining = ms as i64;
                if has_exclusions && !task.milestone && remaining > 0 {
                    let mut cursor = start;
                    let mut calendar_steps = 0;
                    loop {
                        if calendar.dates.is_empty() && cursor.rem_euclid(DAY_MS) == 0 {
                            // Leave the last working week to day-level scheduling so
                            // the endpoint never lands in a trailing excluded day.
                            let weeks = (remaining - 1) / working_week_ms;
                            cursor += weeks * 7 * DAY_MS;
                            remaining -= weeks * working_week_ms;
                            if !valid_unix_ms(cursor) { return Err(bad_time()); }
                        }
                        calendar_steps += 1;
                        if calendar_steps > 100_000 {
                            return Err(ParseError::UnexpectedToken(format!("Unix Gantt exclusion range is too large: {}", task.id)));
                        }
                        let day = cursor.div_euclid(DAY_MS);
                        let next = (day + 1) * DAY_MS;
                        if !calendar.excludes(day) {
                            let available = next - cursor;
                            if remaining <= available { break cursor + remaining; }
                            remaining -= available;
                        }
                        cursor = next;
                        if !valid_unix_ms(cursor) { return Err(bad_time()); }
                    }
                } else {
                    start + remaining
                }
            }
            _ => return Err(bad_time()),
        };
        if !valid_unix_ms(start) || !valid_unix_ms(end) { return Err(bad_time()); }
        if end < start { return Err(reverse_time(task)); }
        slots[i].1 = end;
    }
    Ok(slots)
}


// Store elapsed civil length separately so existing fractions and SVG
// coordinates are unchanged by rounding a large calendar date.
fn resolve_civil_slots(gantt: &GanttAst, graph: &EventGraph, calendar: &WorkingCalendar) -> Result<Vec<(f64, f64)>, ParseError> {
    let mut slots = vec![(0.0, 0.0); gantt.tasks.len()];
    for &event in &graph.order {
        let i = event / 2;
        let task = &gantt.tasks[i];
        let deps = &graph.tasks[i];
        if event % 2 == 0 {
            let mut start = match &task.start {
                GanttStart::Date { date } => date_key(date) as f64,
                _ => deps.after.iter().map(|&from| slots[from].0 + slots[from].1).max_by(f64::total_cmp)
                    .ok_or_else(|| ParseError::UnexpectedToken(format!("Unresolved Gantt start: {}", task.id)))?,
            };
            if !matches!(&task.start, GanttStart::Date { .. }) && task.duration_days > 0.0 && !task.milestone {
                for _ in 0..calendar.dates.len().saturating_add(1).saturating_mul(7) {
                    if !calendar.excludes(start.floor() as i64) { break; }
                    start = start.floor() + 1.0;
                }
            }
            if task.vertical_marker && (!start.is_finite() || !valid_unix_ms((start * DAY_MS as f64).round() as i64)) {
                return Err(ParseError::UnexpectedToken(format!("Invalid Gantt vertical marker date: {}", task.id)));
            }
            slots[i].0 = start;
        } else {
            let start = slots[i].0;
            if task.vertical_marker && task.end_date.as_deref().is_some_and(|date| (date_key(date) as f64) < start) {
                return Err(reverse_time(task));
            }
            let length = if let Some(end) = deps.until.iter().map(|&from| slots[from].0).min_by(f64::total_cmp) {
                if end < start { return Err(reverse_time(task)); }
                end - start
            } else {
                task_length_days(calendar, task, start)
            };
            slots[i].1 = length;
        }
    }
    Ok(slots)
}

fn task_length_days(calendar: &WorkingCalendar, task: &GanttTask, start: f64) -> f64 {
    if let Some(end_date) = &task.end_date {
        return (date_key(end_date) as f64 - start).max(0.0);
    }
    if calendar.is_empty() || task.milestone || task.duration_days <= 0.0 {
        return task.duration_days;
    }
    let mut cursor = start;
    let mut remaining = task.duration_days;
    for _ in 0..100_000 {
        let day = cursor.floor();
        let next = day + 1.0;
        if !calendar.excludes(day as i64) {
            let available = next - cursor;
            if remaining <= available { return cursor + remaining - start; }
            remaining -= available;
        }
        cursor = next;
    }
    cursor - start
}

fn date_key(value: &str) -> i64 {
    let year = value.get(0..4).and_then(|part| part.parse::<i64>().ok()).unwrap_or_default();
    let month = value.get(5..7).and_then(|part| part.parse::<i64>().ok()).unwrap_or_default();
    let day = value.get(8..10).and_then(|part| part.parse::<i64>().ok()).unwrap_or_default();
    days_from_civil(year, month, day)
}

/// Howard Hinnant's days_from_civil algorithm: exact calendar-day arithmetic
/// so `after` dependencies and week durations stay aligned across months.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month_shift = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * month_shift + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}
