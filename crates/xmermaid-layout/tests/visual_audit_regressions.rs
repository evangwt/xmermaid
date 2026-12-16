mod common;

use common::config_for_ast;
use xmermaid_layout::{compute_layout, Bounds, NodeShape};
use xmermaid_parser::parse;

fn intersects(a: &Bounds, b: &Bounds) -> bool {
    a.x + 1.0 < b.x + b.width
        && b.x + 1.0 < a.x + a.width
        && a.y + 1.0 < b.y + b.height
        && b.y + 1.0 < a.y + a.height
}

#[test]
fn kanban_ticket_badge_closes_parenthesis() {
    let source = "kanban\n  discovery[Discovery]\n    spike[WASM renderer spike]@{ ticket: PRD-101 }\n";
    let ast = parse(source).unwrap();
    let layout = compute_layout(&ast, &config_for_ast(&ast));
    let task = &layout.kanban_board.as_ref().unwrap().columns[0].tasks[0];
    assert_eq!(task.label.as_str(), "WASM renderer spike (#PRD-101)");
}

#[test]
fn xychart_reserves_dedicated_title_band_above_axis_title() {
    let plain = "xychart-beta\n  x-axis [W1, W2]\n  y-axis \"Active editors\" 0 --> 100\n  bar [20, 40]\n";
    let titled = "xychart-beta\n  title \"Weekly active editors\"\n  x-axis [W1, W2]\n  y-axis \"Active editors\" 0 --> 100\n  bar [20, 40]\n";
    let plain_ast = parse(plain).unwrap();
    let titled_ast = parse(titled).unwrap();
    let plain_chart = compute_layout(&plain_ast, &config_for_ast(&plain_ast)).xy_chart.unwrap();
    let titled_chart = compute_layout(&titled_ast, &config_for_ast(&titled_ast)).xy_chart.unwrap();
    assert!(
        titled_chart.plot.y >= plain_chart.plot.y + 20.0,
        "titled chart plot.y ({}) must sit below plain chart plot.y ({}) to clear axis title",
        titled_chart.plot.y,
        plain_chart.plot.y
    );
}

#[test]
fn state_composite_scopes_start_end_and_keeps_outer_states_outside_box() {
    let source = r#"stateDiagram-v2
  [*] --> Draft
  Draft --> Reviewing : submit
  Reviewing --> Draft : request changes
  state Reviewing {
    [*] --> Pending
    Pending --> InReview : assign reviewer
    InReview --> [*] : finish
  }
  state check << choice >>
  Reviewing --> check : verdict
  check --> Approved : approve
  state fork_stage << fork >>
  state join_stage << join >>
  Approved --> fork_stage
  fork_stage --> BuildAssets
  fork_stage --> RunChecks
  BuildAssets --> join_stage
  RunChecks --> join_stage
  join_stage --> [*]
"#;
    let ast = parse(source).unwrap();
    let layout = compute_layout(&ast, &config_for_ast(&ast));
    let reviewing_box = layout
        .subgraph_boxes
        .iter()
        .find(|box_item| box_item.id == "Reviewing")
        .expect("Reviewing composite subgraph box");
    assert!(
        !layout.nodes.iter().any(|n| n.id == "Reviewing" && !n.hidden),
        "composite state Reviewing must not also render as a duplicate visible node"
    );
    for outer_id in ["__start__", "__end__", "Draft", "check", "Approved", "fork_stage", "join_stage"] {
        let node = layout
            .nodes
            .iter()
            .find(|n| n.id == outer_id && !n.hidden)
            .unwrap_or_else(|| panic!("missing outer state {outer_id}"));
        assert!(
            !intersects(&reviewing_box.bounds, &node.bounds),
            "outer state {outer_id} ({:?}) overlapped Reviewing box ({:?})",
            node.bounds,
            reviewing_box.bounds
        );
    }
    let start = layout.nodes.iter().find(|n| n.id == "__start__").unwrap();
    let end = layout.nodes.iter().find(|n| n.id == "__end__").unwrap();
    let fork = layout.nodes.iter().find(|n| n.id == "fork_stage").unwrap();
    assert_eq!(start.shape, NodeShape::Circle);
    assert_eq!(end.shape, NodeShape::DoubleCircle);
    assert_eq!(fork.shape, NodeShape::Bar);
    assert!(start.bounds.width <= 20.0 && end.bounds.width <= 22.0);
    assert!(start.label.is_empty() && end.label.is_empty() && fork.label.is_empty());
}

#[test]
fn class_namespaces_never_overlap_or_engulf_external_classes() {
    let source = r#"classDiagram
  namespace Operations {
    class CronScheduler
    class Metrics
  }
  namespace Domain {
    class BatchTask
    class SqlStore
  }
  class Scheduler
  class Store
  class Runner
  class Task
  Task <|-- BatchTask : extends
  Runner *-- "1" Task : owns
  Scheduler o-- "many" Task : queues
  Runner ..> Store : depends on
  CronScheduler ..|> Scheduler : realizes
  SqlStore ..|> Store
  Runner --> "0..n" Metrics : reports to
  BatchTask -- SqlStore : persisted in
"#;
    let ast = parse(source).unwrap();
    let layout = compute_layout(&ast, &config_for_ast(&ast));
    let ops = layout.subgraph_boxes.iter().find(|b| b.id == "Operations").unwrap();
    let domain = layout.subgraph_boxes.iter().find(|b| b.id == "Domain").unwrap();
    assert!(
        !intersects(&ops.bounds, &domain.bounds),
        "Operations ({:?}) and Domain ({:?}) namespace boxes overlap",
        ops.bounds,
        domain.bounds
    );
    for external_id in ["Scheduler", "Store", "Runner", "Task"] {
        let node = layout.nodes.iter().find(|n| n.id == external_id).unwrap();
        assert!(
            !intersects(&ops.bounds, &node.bounds) && !intersects(&domain.bounds, &node.bounds),
            "external class {external_id} ({:?}) overlapped namespace box",
            node.bounds
        );
    }
}

#[test]
fn c4_deployment_leaves_horizontal_room_between_adjacent_nodes_for_relationship_labels() {
    let source = r#"C4Deployment
  title Production Deployment
  Deployment_Node(cloud, "Cloud Region", "AWS us-east-1") {
    Deployment_Node(k8s, "K8s Cluster", "EKS") {
      Container(api, "API Server", "Go", "Handles requests")
      Container(worker, "Worker", "Rust", "Async jobs")
    }
    Deployment_Node(data, "Data Tier", "RDS") {
      ContainerDb(db, "Primary DB", "PostgreSQL", "Stores state")
    }
  }
  Rel(api, db, "Reads/Writes", "TLS")
  Rel(api, worker, "Dispatches", "gRPC")
  Rel(worker, db, "Updates jobs", "TLS")
"#;
    let ast = parse(source).unwrap();
    let layout = compute_layout(&ast, &config_for_ast(&ast));
    let api = layout.nodes.iter().find(|n| n.id == "api").unwrap();
    let worker = layout.nodes.iter().find(|n| n.id == "worker").unwrap();
    let gap = worker.bounds.x - (api.bounds.x + api.bounds.width);
    assert!(
        gap >= 85.0,
        "adjacent deployment nodes need label corridor >= 85px, got {gap}"
    );
}

#[test]
fn swimlanes_sizes_nodes_to_fit_longer_labels_inside_lanes() {
    let source = r#"swimlane-beta LR
  subgraph Customer
    request[Request service]
    provide[Provide details]
    receive[Receive update]
    confirm[Confirm resolution]
  end
  subgraph Support
    triage[Triage request]
  end
  request --> triage
  receive --> confirm
"#;
    let ast = parse(source).unwrap();
    let layout = compute_layout(&ast, &config_for_ast(&ast));
    let confirm = layout.nodes.iter().find(|n| n.id == "confirm").unwrap();
    assert!(
        confirm.bounds.width >= 145.0,
        "Confirm resolution node width ({}) is too narrow for 18-char label",
        confirm.bounds.width
    );
    let customer = layout
        .swimlanes
        .as_ref()
        .unwrap()
        .lanes
        .iter()
        .find(|lane| lane.id == "Customer")
        .unwrap();
    assert!(
        confirm.bounds.x + confirm.bounds.width <= customer.bounds.x + customer.bounds.width - 8.0,
        "confirm node ({:?}) overflows Customer lane ({:?})",
        confirm.bounds,
        customer.bounds
    );
    let receive = layout.nodes.iter().find(|n| n.id == "receive").unwrap();
    assert!(
        !intersects(&receive.bounds, &confirm.bounds),
        "adjacent swimlane nodes receive ({:?}) and confirm ({:?}) must not overlap",
        receive.bounds,
        confirm.bounds
    );
}

#[test]
fn timeline_preserves_title_sections_and_word_boundary_wrapping() {
    let source = r#"timeline
  title Editor platform milestones
  section Foundation
    2023 : Prototype parser
         : WASM spike
         : First demo
    2024 : Public beta
         : Multi-diagram documents
  section Expansion
    2025 : Theme engine
         : Export pipeline
         : 30 diagram families
    2026 : Enterprise rollout
         : On-prem deployment
         : Audit hooks
"#;
    let ast = parse(source).unwrap();
    let layout = compute_layout(&ast, &config_for_ast(&ast));
    assert_eq!(
        layout.pie_title.as_ref().map(|t| t.as_str()),
        Some("Editor platform milestones"),
        "timeline title must be preserved in layout.pie_title"
    );
    assert_eq!(
        layout.subgraph_boxes.len(),
        2,
        "timeline sections Foundation and Expansion must produce 2 subgraph boxes"
    );
    let top_box = layout
        .subgraph_boxes
        .iter()
        .map(|b| b.bounds.y)
        .fold(f64::INFINITY, f64::min);
    assert!(
        top_box >= 44.0,
        "top timeline section ({top_box}) must sit below the rendered chart title"
    );
    let node_2025 = layout
        .nodes
        .iter()
        .find(|n| n.label.as_str().contains("2025"))
        .expect("2025 timeline entry");
    assert!(
        !node_2025.label_lines.iter().any(|line| line.ends_with("fami") || line == "lies"),
        "timeline label wrapping must not split words mid-word: {:?}",
        node_2025.label_lines
    );
}

#[test]
fn requirement_lr_reserves_corridor_for_relationship_labels() {
    let source = r#"requirementDiagram
  direction LR
  requirement sec_req {
    id: REQ-1
    text: Encrypt tokens at rest
    risk: high
    verifymethod: test
  }
  functionalRequirement audit_req {
    id: REQ-2
    text: Log every key rotation
    risk: medium
    verifymethod: inspection
  }
  element kms {
    type: service
    docref: SEC-42
  }
  kms - satisfies -> sec_req
  kms - satisfies -> audit_req
  sec_req - contains -> audit_req
"#;
    let ast = parse(source).unwrap();
    let layout = compute_layout(&ast, &config_for_ast(&ast));
    let kms = layout.nodes.iter().find(|n| n.id == "kms").unwrap();
    let sec = layout.nodes.iter().find(|n| n.id == "sec_req").unwrap();
    let audit = layout.nodes.iter().find(|n| n.id == "audit_req").unwrap();
    let gap1 = sec.bounds.x - (kms.bounds.x + kms.bounds.width);
    let gap2 = audit.bounds.x - (sec.bounds.x + sec.bounds.width);
    assert!(
        gap1 >= 95.0 && gap2 >= 95.0,
        "LR requirement nodes need >= 95px spacing for relationship labels, got {gap1} and {gap2}"
    );
}

#[test]
fn architecture_uses_compact_junction_and_keeps_unowned_junction_outside_groups() {
    let source = r#"architecture-beta
  group edge(cloud)[Edge layer]
  group core(server)[Core services]
  service cdn(internet)[CDN] in edge
  service lb(server)[Load balancer] in edge
  service api(server)[Public API] in core
  service auth(lock)[Auth service] in core
  service db(database)[Primary DB] in core
  service search(search)[Search index] in core
  junction bus
  cdn:R --> L:lb
  lb:R --> L:api
  api:R --> L:auth
  api:R --> L:db
  auth:R --> L:db
  api:B --> T:bus
  bus:R --> L:db
  bus:R --> L:search
"#;
    let ast = parse(source).unwrap();
    let layout = compute_layout(&ast, &config_for_ast(&ast));
    let bus = layout.nodes.iter().find(|n| n.id == "bus").unwrap();
    assert_eq!(bus.shape, NodeShape::Circle);
    assert!(bus.label.is_empty());
    assert!(
        bus.bounds.width <= 20.0 && bus.bounds.height <= 20.0,
        "junction bus should render as compact dot, got {:?}",
        bus.bounds
    );
    let core_box = layout
        .subgraph_boxes
        .iter()
        .find(|b| b.id == "core")
        .expect("core group box");
    assert!(
        !intersects(&core_box.bounds, &bus.bounds),
        "unowned junction bus ({:?}) must stay outside Core services group ({:?})",
        bus.bounds,
        core_box.bounds
    );
}

#[test]
fn flowchart_label_size_covers_monospace_narrow_ascii_lines() {
    let source = r#"timeline
  title Multi-year architecture roadmap
  section Ecosystem
    Q4 2025 : Dark/light contrast certification
            : Plugin & theme token kit
"#;
    let ast = parse(source).unwrap();
    let layout = compute_layout(&ast, &config_for_ast(&ast));
    let node = layout
        .nodes
        .iter()
        .find(|item| item.label.as_str().contains("Q4 2025"))
        .expect("Q4 2025 timeline entry");
    let max_chars = node
        .label_lines
        .iter()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0);
    let mono_required_width = max_chars as f64 * (12.0 * 0.62) + 16.0;
    assert!(
        node.bounds.width >= mono_required_width,
        "node width ({:.1}) must accommodate monospace rendering ({:.1}) for lines {:?}",
        node.bounds.width,
        mono_required_width,
        node.label_lines
    );
}

#[test]
fn state_diagram_parses_and_applies_direction_directive() {
    let source_lr = "stateDiagram-v2\n  direction LR\n  [*] --> Queued\n  Queued --> Active : dispatch\n";
    let source_tb = "stateDiagram-v2\n  direction TB\n  [*] --> Queued\n  Queued --> Active : dispatch\n";
    let ast_lr = parse(source_lr).expect("stateDiagram-v2 should support direction LR");
    let ast_tb = parse(source_tb).expect("stateDiagram-v2 should support direction TB");
    let layout_lr = compute_layout(&ast_lr, &config_for_ast(&ast_lr));
    let layout_tb = compute_layout(&ast_tb, &config_for_ast(&ast_tb));
    let lr_queued = layout_lr.nodes.iter().find(|n| n.id == "Queued").unwrap();
    let lr_active = layout_lr.nodes.iter().find(|n| n.id == "Active").unwrap();
    assert!(
        lr_active.center.x > lr_queued.center.x + 20.0,
        "LR state diagram should place Active right of Queued: {:?} vs {:?}",
        lr_queued.center,
        lr_active.center
    );
    let tb_queued = layout_tb.nodes.iter().find(|n| n.id == "Queued").unwrap();
    let tb_active = layout_tb.nodes.iter().find(|n| n.id == "Active").unwrap();
    assert!(
        tb_active.center.y > tb_queued.center.y + 20.0,
        "TB state diagram should place Active below Queued: {:?} vs {:?}",
        tb_queued.center,
        tb_active.center
    );
}
