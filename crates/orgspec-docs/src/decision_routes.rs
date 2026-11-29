//! The decision rights and forum schedules declared by the public designs, and who decides on
//! each route: the route data of the example pages.

use std::collections::BTreeMap;

use orgspec::routes::PageRoute;

use crate::model::{Organization, Source};

/// The routes of each example page, each with `held_by` and `seats` of its decider as
/// `orgspec simulate` reads them. A decider whose holder the model cannot run is refused by
/// name, as the command refuses it.
pub fn by_document(
    examples: &[Source<Organization>],
) -> Result<BTreeMap<String, Vec<PageRoute<'_>>>, String> {
    examples
        .iter()
        .map(|source| {
            let data = &source.data;
            let routes = orgspec::routes::page_routes(&source.path, &data.parts, &data.links)?;
            Ok((format!("docs/organizations/{}", source.slug), routes))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use orgspec::routes::{DecisionRoute, cadence_value, cadence_variants};

    fn routes(organization: &Organization) -> Vec<DecisionRoute<'_>> {
        orgspec::routes::routes(&organization.parts, &organization.links)
    }

    fn designed(parts_and_links: &str) -> Organization {
        let source = format!(
            "format: orgspec-organization/1\norigin: invented\norganization: example\ntype: base\nsummary: A decision example.\n{parts_and_links}"
        );
        serde_yaml_ng::from_str(&source).unwrap()
    }

    #[test]
    fn multiple_scopes_keep_deciders_distinct_and_use_the_declared_schedule() {
        let organization = designed(
            "parts:\n  local: { block: position }\n  visitor: { block: position }\n  enrol: { block: decision_class }\n  weekly: { block: forum, every: { value: 7d, vary: [7d, 14d] } }\n  round: { block: forum, every: 90s }\nlinks:\n  - { from: local, to: enrol, carries: decides, scope: onsite, mode: sole }\n  - { from: visitor, to: enrol, carries: decides, scope: remote, mode: consent }\n  - { from: weekly, to: enrol, carries: settles }\n  - { from: round, to: enrol, carries: settles, scope: remote }\n",
        );
        let found = routes(&organization);
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].decider, "local");
        assert_eq!(found[0].scope, Some("onsite"));
        assert_eq!(found[0].mode, Some("sole"));
        assert_eq!(found[0].cadence, Some("7d"));
        assert_eq!(found[0].cadence_minutes, Some(10_080.0));
        assert_eq!(found[1].decider, "visitor");
        assert_eq!(found[1].scope, Some("remote"));
        assert_eq!(found[2].forum, Some("round"));
        assert_eq!(found[2].cadence_minutes, Some(1.5));
        assert_eq!(found[2].cadence_variants, None);
    }

    #[test]
    fn forum_variants_keep_the_first_declared_label_of_each_supported_interval() {
        let every = serde_yaml_ng::from_str(
            "{value: 7d, vary: [24h, 1d, 7d, 1w, 90s, 0m, 60s, 525600m, 525601m, never, 7]}",
        )
        .unwrap();
        let variants = cadence_variants(&every).unwrap();
        let intervals: Vec<_> = variants.iter().map(|v| (v.label, v.minutes)).collect();
        assert_eq!(
            intervals,
            [
                ("24h", 1440),
                ("7d", 10080),
                ("60s", 1),
                ("525600m", 525600)
            ]
        );
        assert_eq!(cadence_value(&every), Some("7d"));
        let empty = serde_yaml_ng::from_str("{value: 7d, vary: [15s]}").unwrap();
        assert_eq!(cadence_variants(&empty), Some(Vec::new()));
    }

    #[test]
    fn an_unrecognized_or_missing_cadence_is_not_a_direct_route() {
        let organization = designed(
            "parts:\n  lead: { block: position }\n  agree: { block: decision_class }\n  agree_now: { block: decision_class }\n  calendar: { block: forum, every: fortnightly }\n  unscheduled: { block: forum }\nlinks:\n  - { from: lead, to: agree, carries: decides }\n  - { from: lead, to: agree_now, carries: decides }\n  - { from: calendar, to: agree, carries: settles }\n  - { from: unscheduled, to: agree, carries: settles }\n",
        );
        let found = routes(&organization);
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].forum, Some("calendar"));
        assert_eq!(found[0].cadence, Some("fortnightly"));
        assert_eq!(found[0].cadence_minutes, None);
        assert_eq!(found[1].forum, Some("unscheduled"));
        assert_eq!(found[1].cadence_minutes, None);
        assert_eq!(found[2].forum, None);
        assert_eq!(found[2].cadence_minutes, Some(0.0));
    }

    #[test]
    fn a_design_without_decisions_has_empty_input_for_its_page() {
        let examples = [Source {
            slug: "no-decisions".into(),
            path: "organizations/no-decisions.yaml".into(),
            data: designed("parts: { lead: { block: position } }\n"),
        }];
        assert_eq!(
            serde_json::to_value(by_document(&examples).unwrap()).unwrap(),
            serde_json::json!({"docs/organizations/no-decisions": []}),
        );
    }

    #[test]
    fn each_route_carries_the_holder_kind_and_the_seats_of_its_decider() {
        let examples = [Source {
            slug: "desk".into(),
            path: "organizations/desk.yaml".into(),
            data: designed(
                "parts:\n  board: { block: unit }\n  reviewer: { block: position, held_by: { value: agent, vary: [agent, human] }, seats: { value: 3, vary: { min: 1, max: 5 } } }\n  refund: { block: decision_class }\n  budget: { block: decision_class }\nlinks:\n  - { from: reviewer, to: refund, carries: decides, mode: sole }\n  - { from: board, to: budget, carries: decides, mode: consent }\n",
            ),
        }];
        let data = serde_json::to_value(by_document(&examples).unwrap()).unwrap();
        let routes = &data["docs/organizations/desk"];
        assert_eq!(
            routes[0],
            serde_json::json!({
                "decisionClass": "refund", "decider": "reviewer", "scope": null, "forum": null,
                "cadenceMinutes": 0.0, "cadence": null, "mode": "sole",
                "heldBy": "agent", "seats": 3,
            })
        );
        assert_eq!(
            (&routes[1]["heldBy"], &routes[1]["seats"]),
            (&"human".into(), &1.into())
        );

        let unknown = [Source {
            slug: "robot".into(),
            path: "organizations/robot.yaml".into(),
            data: designed(
                "parts:\n  reviewer: { block: position, held_by: robot }\n  refund: { block: decision_class }\nlinks:\n  - { from: reviewer, to: refund, carries: decides }\n",
            ),
        }];
        assert_eq!(
            by_document(&unknown).unwrap_err(),
            "organizations/robot.yaml: the decider reviewer is held by robot; the model has profiles for human, agent, mixed, service"
        );
    }
}
