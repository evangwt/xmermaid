use xmermaid_layout::{compute_layout, LayoutConfig};

fn geometry(source: &str) -> Vec<(String, f64, f64)> {
    let ast = xmermaid_parser::parse(source).expect("Gantt source must parse");
    compute_layout(&ast, &LayoutConfig::default()).nodes
        .into_iter().map(|node| (node.id, node.bounds.x, node.bounds.width)).collect()
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 0.0001, "coordinate mismatch: {a} vs {b}");
}

#[test]
fn omitted_start_matches_explicit_previous_end_across_sections() {
    let implicit = "gantt\nsection Start\n  Setup :a, 2024-01-01, 1d\nsection Work\n  Setup :24h\n  Review :2d\n";
    let explicit = "gantt\nsection Start\n  Setup :a, 2024-01-01, 1d\nsection Work\n  Setup :after a, 24h\n  Review :after gantt-task-2, 2d\n";
    let rows = geometry(implicit);
    assert_eq!(rows, geometry(explicit));
    close(rows[0].1 + rows[0].2, rows[1].1);
    close(rows[1].1 + rows[1].2, rows[2].1);
}

#[test]
fn relative_tasks_skip_weekend_before_their_start_and_count_from_resolved_date() {
    let head = "gantt\nexcludes weekends\n  Start :s, 2024-01-05, 1d\n  Process :p, after s, 1d\n";
    let explicit = format!("{head}  Review :after p, 1d\n");
    let rows = geometry(&explicit);
    let day = rows[0].2;
    close(rows[1].1, rows[0].1 + 3.0 * day);
    close(rows[1].2, day);
    close(rows[2].1, rows[1].1 + day);
    close(rows[2].2, day);
    assert_eq!(rows, geometry(&format!("{head}  Review :1d\n")));
}

#[test]
fn real_task_id_wins_over_an_earlier_matching_display_label() {
    let rows = geometry("gantt\n  primary :first, 2024-01-01, 1d\n  Prep :primary, 2024-01-04, 1d\n  Review :1d\n");
    close(rows[1].1 + rows[1].2, rows[2].1);
    assert_eq!(rows, geometry("gantt\n  primary :first, 2024-01-01, 1d\n  Prep :primary, 2024-01-04, 1d\n  Review :after primary, 1d\n"));
}

#[test]
fn direct_chain_is_deterministic_but_never_invents_the_first_start() {
    assert!(xmermaid_parser::parse("gantt\n  Unscheduled :1d").is_err());
    let mut source = String::from("gantt\n  Start :origin, 2024-01-01, 1d\n");
    for i in 0..768 { source.push_str(&format!("  Task {i} :1d\n")); }
    let rows = geometry(&source);
    assert_eq!(rows.len(), 769);
    for pair in rows.windows(2) { close(pair[0].1 + pair[0].2, pair[1].1); }
}

#[test]
fn invalid_duration_is_an_error_instead_of_a_panic_or_infinite_span() {
    let localized = "gantt\n  Start :2024-01-01, 1d\n  Invalid :一小时\n";
    let impossible = "gantt\n  Start :2024-01-01, 1d\n  Invalid :1e308w\n";
    assert!(xmermaid_parser::parse(localized).is_err());
    assert!(xmermaid_parser::parse(impossible).is_err());
}
