use xmermaid_parser::{parse, DiagramAst, GanttStart};

fn require_error(source: &str, message: &str) {
    let error = parse(source).expect_err("a schedule without a valid calendar or task graph must not parse");
    assert!(error.to_string().contains(message), "unexpected error: {error}");
}

#[test]
fn invalid_calendar_values_do_not_roll_to_another_day() {
    require_error("gantt\n Launch :2024-02-30, 1d", "start date");
    require_error("gantt\n Launch :1900-02-29, 1d", "start date");
    require_error("gantt\n Launch :2024-04-30, 2024-04-31", "duration");
    require_error("gantt\n excludes 2024-11-31\n Launch :2024-11-28, 1d", "valid date");
}

#[test]
fn valid_leap_dates_and_reordered_formats_are_unchanged() {
    let source = "gantt\n dateFormat DD-MM-YYYY\n Leap :29-02-2000, 1d\n Month :30-04-2024, 1d";
    let DiagramAst::Gantt(plan) = parse(source).expect("valid civil dates") else { panic!("Gantt") };
    assert!(matches!(&plan.tasks[0].start, GanttStart::Date { date } if date=="2000-02-29"));
    assert!(matches!(&plan.tasks[1].start, GanttStart::Date { date } if date=="2024-04-30"));
}

#[test]
fn every_named_predecessor_must_exist_even_when_one_target_is_valid() {
    require_error("gantt\n Ready :ready, 2024-01-01, 2d\n Ship :after missing, 1d", "Unknown Gantt dependency: missing");
    require_error("gantt\n Ready :ready, 2024-01-01, 2d\n Ship :after ready missing, 1d", "Unknown Gantt dependency: missing");
}

#[test]
fn dependency_cycles_include_self_links_and_previous_task_shorthand() {
    require_error("gantt\n A :a, after a, 1d", "Cyclic Gantt dependencies");
    require_error("gantt\n A :a, after b, 1d\n B :b, after a, 1d", "Cyclic Gantt dependencies");
    require_error("gantt\n A :a, after gantt-task-2, 1d\n B :1d", "Cyclic Gantt dependencies");
}

#[test]
fn ids_must_be_unique_and_label_only_references_must_be_unambiguous() {
    require_error("gantt\n Ready :key, 2024-01-01, 2d\n Other :key, 2024-01-04, 1d", "Duplicate Gantt task ID: key");
    require_error("gantt\n Ready :a, 2024-01-01, 1d\n Ready :b, 2024-01-04, 1d\n Ship :after Ready, 1d", "Ambiguous Gantt dependency: Ready");
    assert!(parse("gantt\n Ready :a, 2024-01-01, 1d\n Ready :b, 2024-01-04, 1d\n Ship :1d").is_ok());
}

#[test]
fn exclude_all_weekdays_is_not_an_infinite_or_fabricated_schedule() {
    require_error(
        "gantt\n excludes weekends, monday, tuesday, wednesday, thursday, friday\n A :2024-01-01, 1d",
        "Gantt exclusions leave no working weekdays",
    );
}
