use xmermaid_layout::{compute_layout, LayoutConfig};
use xmermaid_parser::{parse, DiagramAst, GanttExclusion, GanttStart};

#[test]
fn explicit_date_spellings_map_to_identical_layouts_and_ast_dates() {
    let cases = [
        ("YYYY-MM-DD", "2024-02-28", "2024-03-04", "2024-02-29"),
        ("YYYY/MM/DD", "2024/02/28", "2024/03/04", "2024/02/29"),
        ("DD.MM.YYYY", "28.02.2024", "04.03.2024", "29.02.2024"),
        ("YYYYMMDD", "20240228", "20240304", "20240229"),
        ("MMDDYYYY", "02282024", "03042024", "02292024"),
    ];
    let mut baseline = None;
    for (format, start, end, exclude) in cases {
        let source = format!("gantt\n dateFormat {format}\n excludes {exclude}\n Prepare :p, {start}, 2d\n Check :c, {start}, {end}\n Ship :s, after c p, 1d");
        let ast = parse(&source).unwrap_or_else(|e| panic!("{format}: {e}"));
        let DiagramAst::Gantt(gantt) = &ast else {
            panic!("not a gantt diagram")
        };
        assert!(matches!(&gantt.tasks[0].start, GanttStart::Date { date } if date=="2024-02-28"));
        assert_eq!(gantt.tasks[1].end_date.as_deref(), Some("2024-03-04"));
        assert_eq!(
            gantt.excludes.as_slice(),
            &[GanttExclusion::Date {
                date: "2024-02-29".to_owned()
            }]
        );
        let rendered =
            serde_json::to_string(&compute_layout(&ast, &LayoutConfig::default())).unwrap();
        if let Some(other) = &baseline {
            assert_eq!(&rendered, other);
        } else {
            baseline = Some(rendered);
        }
    }
}

#[test]
fn native_iso_holidays_are_valid_alongside_the_configured_format() {
    let equivalent = [
        "excludes 29.02.2024, 01.03.2024",
        "excludes 29.02.2024, 2024-03-01",
    ];
    let mut layouts = Vec::new();
    for exclusion in equivalent {
        let ast = parse(&format!("gantt\n dateFormat DD.MM.YYYY\n {exclusion}\n Work :w, 28.02.2024, 2d\n Next :n, after w, 1d")).unwrap();
        let layout = compute_layout(&ast, &LayoutConfig::default());
        assert_eq!(
            layout.nodes[0].bounds.width,
            4.0 * layout.nodes[1].bounds.width
        );
        layouts.push(serde_json::to_string(&layout).unwrap());
    }
    assert_eq!(layouts[0], layouts[1]);
}

#[test]
fn unix_uses_the_same_normalized_iso_holidays_without_losing_ms() {
    let source = "gantt\n dateFormat X\n excludes 2024-03-01\n A :a, 1709251199.998, 2ms\n B :b, after a, 3ms";
    let ast = parse(source).unwrap();
    let DiagramAst::Gantt(gantt) = &ast else {
        panic!("not a gantt diagram")
    };
    assert_eq!(
        gantt.excludes.as_slice(),
        &[GanttExclusion::Date {
            date: "2024-03-01".to_owned()
        }]
    );
    let v = compute_layout(&ast, &LayoutConfig::default());
    let a = &v.nodes[0].bounds;
    let b = &v.nodes[1].bounds;
    assert!((b.width / a.width - 1.5).abs() < 1e-8);
    let elapsed_ms = (b.x - a.x) / (a.width / 2.0);
    assert!((elapsed_ms - 86_400_002.0).abs() < 1e-5);
}

#[test]
fn impossible_dates_or_ambiguous_formats_never_get_guessed() {
    let bad = [
        ("YYYY-MM/DD", "2024-02/29"),
        ("YYYY-MM-MM", "2024-02-29"),
        ("YYYY-MM", "2024-02"),
        ("YYYY/MM/DD", "2024-02-29"),
        ("YYYY/MM/DD", "2024/2/29"),
        ("DD.MM.YYYY", "29.02.1900"),
        ("DDMMYYYY", "31042024"),
        ("YYYYMMDD", "202402290"),
        ("YYYYMMDD", "2024二229"),
        ("YYYY..MM.DD", "2024..02.29"),
    ];
    for (format, date) in bad {
        let src = format!("gantt\n dateFormat {format}\n A :a, {date}, 1d");
        let error = parse(&src).unwrap_err().to_string();
        assert!(
            error.contains("dateFormat") || error.contains("start date"),
            "{error}"
        );
    }
    assert!(
        parse("gantt\n dateFormat DD.MM.YYYY\n excludes 1900-02-29\n A :28.02.1900, 1d")
            .unwrap_err()
            .to_string()
            .contains("valid date")
    );
    assert!(
        parse("gantt\n dateFormat YYYY/MM/DD\n A :2024/02/28, 2024/02/30")
            .unwrap_err()
            .to_string()
            .contains("end must be a valid date")
    );
}

#[test]
fn same_calendar_chart_can_mix_declared_input_patterns_without_moving_its_axis() {
    let source = "gantt\n dateFormat DD.MM.YYYY\n A :a, 29.02.2024, 1d\n dateFormat YYYYMMDD\n B :b, 20240301, 1d";
    let original = "gantt\n A :a, 2024-02-29, 1d\n B :b, 2024-03-01, 1d";
    let render = |input| {
        serde_json::to_string(&compute_layout(
            &parse(input).unwrap(),
            &LayoutConfig::default(),
        ))
        .unwrap()
    };
    assert_eq!(render(source), render(original));
}
