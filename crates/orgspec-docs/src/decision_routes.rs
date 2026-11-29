//! The decision rights and forum schedules declared by the public designs.

use std::collections::BTreeMap;

use orgspec::node::duration_seconds;
use serde::Serialize;
use serde_yaml_ng::Value;

use crate::model::{Link, Organization, Source};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct DecisionRoute<'a> {
    decision_class: &'a str,
    decider: &'a str,
    scope: Option<&'a str>,
    forum: Option<&'a str>,
    cadence_minutes: Option<f64>,
    cadence: Option<&'a str>,
    mode: Option<&'a str>,
}

struct Forum<'a> {
    name: &'a str,
    scope: Option<&'a str>,
    cadence: Option<&'a str>,
}

fn routes(organization: &Organization) -> Vec<DecisionRoute<'_>> {
    let mut forums: BTreeMap<&str, Vec<Forum<'_>>> = BTreeMap::new();
    for link in organization
        .links
        .iter()
        .filter(|link| link.carries == "settles")
    {
        if let Some(part) = organization.parts.get(&link.from)
            && part.block == "forum"
        {
            forums.entry(&link.to).or_default().push(Forum {
                name: &link.from,
                scope: link.scope.as_deref(),
                cadence: part.every.as_ref().and_then(cadence_value),
            });
        }
    }

    let mut routes = Vec::new();
    for link in organization
        .links
        .iter()
        .filter(|link| link.carries == "decides")
    {
        if !organization.parts.contains_key(&link.from)
            || !organization
                .parts
                .get(&link.to)
                .is_some_and(|part| part.block == "decision_class")
        {
            continue;
        }
        let scope = link.scope.as_deref();
        let start = routes.len();
        for forum in forums.get(link.to.as_str()).into_iter().flatten() {
            if forum.scope.is_none() || forum.scope == scope {
                routes.push(decision_route(link, Some(forum)));
            }
        }
        if routes.len() == start {
            routes.push(decision_route(link, None));
        }
    }
    routes
}

fn decision_route<'a>(link: &'a Link, forum: Option<&Forum<'a>>) -> DecisionRoute<'a> {
    let cadence = forum.and_then(|forum| forum.cadence);
    DecisionRoute {
        decision_class: &link.to,
        decider: &link.from,
        scope: link.scope.as_deref(),
        forum: forum.map(|forum| forum.name),
        cadence_minutes: match forum {
            None => Some(0.0),
            Some(_) => cadence
                .and_then(duration_seconds)
                .filter(|seconds| *seconds > 0)
                .map(|seconds| seconds as f64 / 60.0),
        },
        cadence,
        mode: link.mode.as_deref(),
    }
}

fn cadence_value(value: &Value) -> Option<&str> {
    value.get("value").unwrap_or(value).as_str()
}

pub fn by_document(examples: &[Source<Organization>]) -> BTreeMap<String, Vec<DecisionRoute<'_>>> {
    examples
        .iter()
        .map(|source| {
            (
                format!("docs/organizations/{}", source.slug),
                routes(&source.data),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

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
            serde_json::to_value(by_document(&examples)).unwrap(),
            serde_json::json!({"docs/organizations/no-decisions": []}),
        );
    }
}
