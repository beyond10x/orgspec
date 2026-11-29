//! Every rule form and the default: one design that holds it and one that breaks it.

use super::common::{design, design_with, fixtures, type_doc, violated, yaml_files};

/// The fixture name of a rule form, and the rule and subject of every violation of the design
/// that breaks it.
const FORMS: &[(&str, &[(&str, &str)])] = &[
    (
        "holders",
        &[
            ("keeper_does_not_audit", "safe"),
            ("till_has_two_keepers", "safe"),
            ("till_has_two_keepers", "till"),
        ],
    ),
    (
        "chain",
        &[
            ("escalation_ends_at_human", "mender"),
            ("escalation_ends_at_human", "sorter"),
        ],
    ),
    (
        "parts",
        &[
            ("line_unit_staffed", "stacks"),
            ("one_governing_unit", "library"),
        ],
    ),
    ("links", &[("offering_has_responsible", "lending")]),
    (
        "forbid",
        &[
            (
                "agent_decides_directly_only_reversible",
                "sorter->disposal:decides",
            ),
            ("agent_decides_only_reversible", "head->sorter:delegates"),
            ("agent_decides_only_reversible", "sorter->disposal:decides"),
            ("agent_receives_no_irreversible", "head->sorter:delegates"),
        ],
    ),
    ("separate", &[("proposer_does_not_approve", "head")]),
    (
        "within",
        &[
            ("borrow_within_parent", "keeper->head:borrows_from"),
            ("refer_within_organization", "helper->head:refers_to"),
            ("stand_in_within_unit", "stacker->head:stands_in"),
        ],
    ),
    (
        "span-depth",
        &[
            ("depth_limited", "junior"),
            ("span_in_seats_limited", "head"),
            ("span_limited", "head"),
        ],
    ),
    (
        "value",
        &[
            ("agent_share_bounded", "sorters"),
            ("forum_meets_regularly", "weekly"),
            ("forum_meets_regularly", "yearly"),
            ("line_unit_basis", "desk"),
        ],
    ),
    (
        "border",
        &[
            ("agent_off_border", "library"),
            ("border_decides_reversible", "clerk->disposal:decides"),
            ("inside_forum_meets_weekly", "weekly"),
        ],
    ),
    (
        "steps",
        &[
            ("intake_before_review", "weeding"),
            ("review_before_decision", "lending"),
            ("review_before_decision", "weeding"),
        ],
    ),
    (
        "in-kind",
        &[
            ("shelf_team_has_no_agent", "library"),
            ("small_team_seats_few", "binder"),
        ],
    ),
    (
        "value-link",
        &[
            ("agent_escalates_within_a_day", "sorter->head:escalates"),
            ("delegation_limit_bounded", "head->clerk:delegates"),
            ("delegation_limit_bounded", "head->sorter:delegates"),
            ("irreversible_decided_by_consent", "head->disposal:decides"),
        ],
    ),
    ("forum", &[("line_unit_convened", "stacks")]),
];

/// The design of a form that holds or breaks it, with its assignments when it has some.
fn form_design(form: &str, side: &str) -> orgspec::check::DesignReport {
    let file = format!("rules/designs/{form}-{side}.yaml");
    let assignments = format!("rules/assignments/{form}-{side}.yaml");
    if fixtures().join(&assignments).is_file() {
        design_with(&file, &assignments)
    } else {
        design(&file)
    }
}

#[test]
fn every_rule_form_is_held_by_one_design_and_broken_by_another() {
    for (form, expected) in FORMS {
        let holds = form_design(form, "holds");
        assert!(holds.valid, "{form}: {:#?}", holds.violations);
        assert!(holds.violations.is_empty(), "{form}");
        for (rule, _) in *expected {
            assert_eq!(holds.kpis.get(*rule), Some(&0), "{form}: kpi {rule}");
        }
        let breaks = form_design(form, "breaks");
        assert_eq!(
            violated(&breaks),
            *expected,
            "{form}: {:#?}",
            breaks.violations
        );
        assert!(!breaks.valid, "{form}");
        assert_eq!(breaks.exit_code(), 1, "{form}");
        for (rule, _) in *expected {
            let count = expected.iter().filter(|(r, _)| r == rule).count();
            assert_eq!(breaks.kpis.get(*rule), Some(&count), "{form}: kpi {rule}");
        }
    }
}

#[test]
fn every_design_of_the_rule_fixtures_is_one_of_a_pair() {
    assert_eq!(yaml_files("rules/designs").len(), 2 * (FORMS.len() + 2));
}

#[test]
fn the_in_kind_key_selects_by_the_kind_of_the_unit_a_part_is_in() {
    let report = design("rules/designs/in-kind-breaks.yaml");
    let message = |rule: &str| {
        let found = report.violations.iter().find(|v| v.rule == rule);
        found.unwrap_or_else(|| panic!("{rule}")).message.clone()
    };
    assert_eq!(
        message("shelf_team_has_no_agent"),
        "has 1 part(s) matching {block: position, held_by: agent|mixed, in_kind: shelf_team}, more than max 0"
    );
    assert_eq!(message("small_team_seats_few"), "`seats: 3` is above max 2");
}

#[test]
fn a_value_rule_over_links_names_the_link_and_its_field() {
    let report = design("rules/designs/value-link-breaks.yaml");
    let message = |subject: &str| {
        let found = report.violations.iter().find(|v| v.subject == subject);
        found.unwrap_or_else(|| panic!("{subject}")).message.clone()
    };
    assert_eq!(
        message("head->clerk:delegates"),
        "`limit: 900` is above max 500"
    );
    assert_eq!(message("head->sorter:delegates"), "states no `limit`");
    assert_eq!(
        message("sorter->head:escalates"),
        "`after: 3d` is above max 1d"
    );
    assert_eq!(
        message("head->disposal:decides"),
        "`mode: sole` is none of consent, unanimous"
    );
}

#[test]
fn a_forbid_over_delegations_names_the_class_it_passes() {
    let report = design("rules/designs/forbid-breaks.yaml");
    let found = report
        .violations
        .iter()
        .find(|v| v.rule == "agent_receives_no_irreversible")
        .expect("agent_receives_no_irreversible");
    assert_eq!(
        found.message,
        "no link carrying delegates may run from {} to {block: position, held_by: agent} \
         passing a class matching {block: decision_class, reversible: false}"
    );
}

#[test]
fn a_default_with_direction_in_adds_the_link_into_the_part() {
    let report = design("rules/designs/default-in-holds.yaml");
    assert!(report.valid, "{:#?}", report.violations);
    assert!(report.violations.is_empty(), "{:#?}", report.violations);
    assert_eq!(
        report.defaults["arbiter_decides"],
        ["judge->lending:decides", "judge->disposal:decides"]
    );
    assert_eq!(report.links, 5);
    assert_eq!(report.kpis["class_without_decider"], 0);
}

#[test]
fn a_default_with_direction_in_adds_nothing_when_two_parts_match() {
    let report = design("rules/designs/default-in-breaks.yaml");
    assert_eq!(violated(&report), [("class_without_decider", "lending")]);
    assert!(report.defaults["arbiter_decides"].is_empty());
    assert_eq!(report.links, 4);
    assert_eq!(report.exit_code(), 1);
}

#[test]
fn a_rule_or_default_of_the_wrong_shape_for_its_direction_or_target_is_not_read() {
    use orgspec::node::parse;
    use orgspec::types::read;
    use std::path::Path;
    let read_type = |body: &str| {
        let text = format!("format: orgspec-type/1\ntype: t\n{body}");
        read(&parse(&text).unwrap(), "t", Path::new("t.yaml")).map(|_| ())
    };
    for (body, wanted) in [
        (
            "defaults:\n  - { id: d, each: {}, carries: decides, direction: in, to: {} }\n",
            "defaults[0]: `direction: in` names the other end under `from`, not `to`",
        ),
        (
            "defaults:\n  - { id: d, each: {}, carries: decides, from: {} }\n",
            "defaults[0]: `direction: out` names the other end under `to`, not `from`",
        ),
        (
            "defaults:\n  - { id: d, each: {}, carries: decides, direction: sideways, to: {} }\n",
            "defaults[0].direction: `sideways` is none of in, out",
        ),
        (
            "rules:\n  - { id: r, rule: value, each: {}, carries: decides, field: mode }\n",
            "rules[0]: `each` picks parts and `carries` picks links; a value rule takes one",
        ),
        (
            "rules:\n  - { id: r, rule: value, from: {}, field: limit }\n",
            "rules[0]: `from` and `to` pick the ends of links and need `carries`",
        ),
        (
            "rules:\n  - { id: r, rule: forbid, carries: decides, class: {} }\n",
            "rules[0]: `class` picks the class a delegation passes and needs `carries: delegates`",
        ),
        (
            "rules:\n  - { id: r, rule: forbid, carries: accountable, delegated: false }\n",
            "rules[0]: `delegated` says whether a delegation is held to a forbid over `decides` and needs `carries: decides`",
        ),
        (
            "rules:\n  - { id: r, rule: forbid, carries: decides, delegated: maybe }\n",
            "rules[0].delegated: expected true or false",
        ),
    ] {
        let error = read_type(body).expect_err(body);
        assert!(error.contains(wanted), "{body}: {error}");
    }
}

#[test]
fn the_messages_say_what_was_counted() {
    let message = |file: &str, rule: &str| {
        let report = design(file);
        let found = report.violations.iter().find(|v| v.rule == rule);
        found.unwrap_or_else(|| panic!("{rule}")).message.clone()
    };
    let parts = message("rules/designs/parts-breaks.yaml", "one_governing_unit");
    assert!(parts.contains("has 2 part(s)"), "{parts}");
    assert!(parts.contains("more than max 1"), "{parts}");
    let span = message(
        "rules/designs/span-depth-breaks.yaml",
        "span_in_seats_limited",
    );
    assert!(span.starts_with("7 seat(s) report to it"), "{span}");
    let depth = message("rules/designs/span-depth-breaks.yaml", "depth_limited");
    assert!(depth.contains("has 3 links"), "{depth}");
    let value = message("rules/designs/value-breaks.yaml", "agent_share_bounded");
    assert_eq!(value, "`agent_share: 0.9` is above max 0.75");
    let chain = |subject: &str| {
        let report = design("rules/designs/chain-breaks.yaml");
        let found = report.violations.iter().find(|v| v.subject == subject);
        found.unwrap_or_else(|| panic!("{subject}")).message.clone()
    };
    assert_eq!(
        chain("sorter"),
        "a chain of `escalates` ends at `checker`, which matches no {block: position, held_by: human}"
    );
}

#[test]
fn a_steps_rule_names_the_step_and_the_step_it_misses() {
    let report = design("rules/designs/steps-breaks.yaml");
    let message = |rule: &str, subject: &str| {
        let found = report
            .violations
            .iter()
            .find(|v| v.rule == rule && v.subject == subject);
        found
            .unwrap_or_else(|| panic!("{rule} {subject}"))
            .message
            .clone()
    };
    assert_eq!(
        message("review_before_decision", "lending"),
        "step 2 `lend` matches {activity: decide} and no step before it matches {activity: review, role_kind: auditor}"
    );
    assert_eq!(
        message("review_before_decision", "weeding"),
        "step 3 `drop` matches {activity: decide} and no step before it matches {activity: review, role_kind: auditor}"
    );
}

#[test]
fn the_border_key_selects_by_the_border_list_of_the_design() {
    let report = design("rules/designs/border-breaks.yaml");
    let found = report
        .violations
        .iter()
        .find(|v| v.rule == "agent_off_border")
        .expect("agent_off_border");
    assert_eq!(
        found.message,
        "has 1 part(s) matching {block: position, border: true, held_by: agent}, more than max 0"
    );
}

#[test]
fn a_chain_that_closes_a_cycle_has_no_end() {
    use orgspec::graph::graph;
    use orgspec::rules::chain_ends;
    let g = graph([("a", "b"), ("b", "c"), ("c", "b"), ("d", "e")]);
    assert_eq!(
        chain_ends(&g, "a"),
        Err(vec!["b".to_string(), "c".to_string()])
    );
    assert_eq!(chain_ends(&g, "d"), Ok(vec!["e".to_string()]));
    assert_eq!(chain_ends(&g, "e"), Ok(vec![]));
}

#[test]
fn a_default_adds_the_link_the_design_left_unsaid() {
    let report = design("rules/designs/default-holds.yaml");
    assert!(report.valid, "{:#?}", report.violations);
    assert_eq!(
        report.defaults["steward_answers"],
        ["sorter->head:answers_to", "fetcher->warden:answers_to"]
    );
    assert_eq!(report.links, 8);
    assert_eq!(report.kpis["agent_without_accountable_human"], 0);
}

#[test]
fn a_default_adds_nothing_when_two_parts_match_and_the_rule_reports() {
    let report = design("rules/designs/default-breaks.yaml");
    assert_eq!(
        violated(&report),
        [("agent_without_accountable_human", "sorter")]
    );
    assert!(report.defaults["steward_answers"].is_empty());
    assert_eq!(report.links, 3);
    assert_eq!(report.exit_code(), 1);
}

#[test]
fn every_type_of_the_fixtures_is_accepted() {
    let dirs = [
        "accepted",
        "composition/types",
        "rules/types",
        "structure/types",
        "typepath/shelf",
    ];
    let mut checked = 0;
    for file in dirs.iter().flat_map(|dir| yaml_files(dir)) {
        if file.ends_with("notes.yaml") {
            continue;
        }
        let report = type_doc(&file);
        assert!(report.valid, "{file}: {:#?}", report.refusals);
        assert_eq!(report.exit_code(), 0, "{file}");
        checked += 1;
    }
    assert_eq!(checked, 24);
}

#[test]
fn a_type_that_uses_every_key_is_read() {
    let report = type_doc("accepted/full.yaml");
    assert_eq!(report.name, "full");
    assert_eq!(report.types, ["base", "lower", "full"]);
    assert_eq!(
        (
            report.kinds,
            report.links,
            report.rules,
            report.defaults,
            report.kpis
        ),
        (2, 1, 5, 1, 3)
    );
}
