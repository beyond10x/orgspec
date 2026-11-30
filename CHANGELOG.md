# Changelog

## [Unreleased]

- Site: a measured UX loop for the documentation site (`ux/README.md`). `task ux` checks every
  page of the sitemap at 1366x768 and 1280x720 in both themes (no horizontal overflow, navbar,
  theme toggle and sidebar in view, no truncated text, reduced motion, axe-core 0 serious or
  critical), runs a deterministic screen-only user and a keyboard-only pass through 8 reader
  tasks, and holds their counts in a ratchet, `ux/baseline.json`. The step runs in the Pages
  workflow after the site build. Gate failures the site shows today are findings
  (`ux/findings/`) listed in `ux/known-failing.json`.
- Site build: `scripts/build-docs-simulation.sh` installs the `wasm-bindgen` CLI it calls
  (`scripts/wasm-bindgen-cli.sh install`) into `${CARGO_TARGET_DIR:-target}/tools/`, checking
  the SHA-256 of the release archive and the version the CLI reports, and calls it by path; a
  `wasm-bindgen` of another version on PATH no longer stops `task docs`.
  `scripts/wasm-bindgen-cli.pin` names the version and the digests (x86_64 and aarch64 Linux);
  `task check:docs` fails when the version differs from the `wasm-bindgen` pin of
  `crates/orgspec-sim` (tested by `scripts/wasm-bindgen-cli.test.sh`). The Pages workflow uses
  the same script instead of its own copy of version and digest.
- Gate: `scripts/check-public.sh` lists a directory that is no git checkout (the copy on a
  build node) through an empty repository of its own (`git ls-files -co --exclude-standard`),
  so it skips every path `.gitignore` ignores there as in a checkout. Before, it read every
  file of the copy, and after a routed `task docs` the gate failed on `website/node_modules`,
  `website/build` and `website/.docusaurus`. The script now needs git and exits 2 without it.
- Gate: `task test` reads the ten slowest tests from the output of `cargo nextest run`
  (`scripts/slowest-tests.sh`, tested by `scripts/slowest-tests.test.sh`) instead of nextest's
  `junit.xml`, which stays on the build node when cargo runs there; the list was empty on a
  node. The step fails, naming the file, when it finds no test timing. The JUnit report is no
  longer written (`.config/nextest.toml`).
- The example pages read `held_by` and `seats` of the decider as `orgspec simulate` does: the
  route data carries `heldBy` and `seats` per route, and the wasm exports `begin_decisions`,
  `simulate_decisions` and `measure_variant` take them after the meeting interval (wasm API
  version 4). A page and the command now give the same readings for one design, route, load
  and seed; the readings of a page change, since its decider no longer is one seat that is
  always present and never wrong. The route of a decider shows its holder kind and seats, and
  the model assumptions state the default profiles. `orgspec simulate` reads as before.

## [0.7.0] - 2026-11-29

- Gate: the conformance suite of `blocks/` is synthesized only in the slow lane
  (`task slow:blocks`), which writes the committed record `blocks-suite.digest` (digest of the
  sources, SHA-256 of the suite). `task check` runs the cached suite the record names and
  refuses, naming the slow lane, when the record is stale or the suite is not cached; it runs
  `check:blocks` beside the other parts. CI synthesizes in the job `blocks-suite` only when
  `actions/cache` holds no suite of the digest. A synthesis inside the gate took the gate to
  117-172 s on a cache miss.
- `org.work`: an output of a work item (`Output`, `org.shared.OutputId`) goes to a party
  outside the organization (`to`, a relationship). It is drafted (`DraftOutput`), approved by a
  position (`ApproveOutput`) and sent (`SendOutput`); sending a Drafted output is refused
  (`OutputNotApproved`). A change of an Approved output (`ChangeOutput`, outcome
  `approval-voided`) clears the approval and emits `OutputApprovalVoided` beside
  `OutputChanged`; a Sent output is not changed. View `Outputs`.
- `org.work`: a Done work item is reopened (`ReopenWorkItem`, event `WorkItemReopened`, field
  `reopened_at`): it is Open again at its position and its `closed_at` is cleared. Done is no
  longer a terminal state; a Dropped item is not reopened.
- `org.escalation`: a level names the channel it is reached through (`PathLevel.via`, optional),
  and one seat may be asked again at a later level. In a design, `via` on an `escalates` link
  names a channel part, and one part may escalate to the same seat on several links.
- `org.escalation`: a level may ask whoever holds the stuck subject at that moment (`Asked`
  variant `Holder`, value `Current`). An escalation may be raised at the request of a party
  outside the organization (`requested_by` on `Raise`, `EscalationRaised`, the entity and its
  views). A Resolved escalation is reopened at the level that resolved it (`Reopen`, event
  `EscalationReopened`, field `reopened_at`); Resolved is no longer a terminal state.
- `org.relationship`: an assessment of a relationship, `org.relationship.Health` (healthy, at
  risk, unhappy) with its evidence (`AssessRelationship`, event `RelationshipAssessed`). The row
  keeps the latest (`health`, `health_evidence`, `assessed_at`, also in the `Relationships`
  view), which the view `LatestAssessment` shows for one relationship; an ended relationship is
  refused (`RelationshipAlreadyEnded`).
- `org.obligation`: a state `NonComplianceAccepted`, an obligation the organization decided not
  to comply with, accepting the consequence (`AcceptNonCompliance`, event
  `NonComplianceAccepted`, fields `noncompliance_decision` and `accepted_consequence`, also in
  the `Obligations` view). It is refused without a decision on record and taken
  (`NonComplianceWithoutDecision`); from it the obligation is met again or stops applying. Six
  synthesized scenarios through the accepting branch join the known failures under the existing
  root (`ESS-CF-OUTCOME` beside `ESS-SYNTH-008`: the arranged decision is never decided); the
  hand-written scenario `cafe-noncompliance-accepted` reaches each of their outcomes.
- `org.obligation`: a policy control meets one of the organization's own policies, with no
  obligation behind it (`org.obligation.PolicyControl`, identifier
  `org.shared.PolicyControlId`; `SetPolicyControl`, `RecordPolicyEvidence`,
  `RetirePolicyControl`; events `PolicyControlSet`, `PolicyEvidenceRecorded`,
  `PolicyControlRetired`; views `PolicyControls` and `ControlsOfPolicy`). An unknown or retired
  policy takes none (`PolicyNotFound`, `PolicyRetired`).
- Rule form `forbid` takes `class`, beside `carries: delegates`: a selector of the decision
  class a delegation passes; only a delegation of such a class is refused. `delegated: false`,
  beside `carries: decides`, leaves delegations out of the rule. The type `agent-operated`
  refuses a delegation of an irreversible class to a position held only by agents with a rule
  of its own, `agent_not_delegated_irreversible`; `agent_decides_only_reversible` now refuses
  only a `decides` link, so a design names the path that broke it.
- A decision class carries a default wait: how long a decision of the class waits for its
  decider before its default option is taken. `org.decision`: `default_wait` on
  `DecisionClass`, on `DeclareDecisionClass`, on `DecisionClassDeclared` and in the
  `DecisionClasses` view; an irreversible class with a wait is refused
  (`DefaultWaitOnIrreversibleClass`). That a decision is due the wait after it is opened is
  not held (no time plus duration in a guard). In a design, `decision_class` takes
  `default_wait`, a duration; on a class that is not reversible it is `bad_value`.
- A decision right may be held by any one of several positions. `org.decision`: the decider
  takes `any_of`, a list of two or more positions, beside `position` and `body` (exactly one
  of the three, `DeciderNotExactlyOne`); a decision under such a right is decided by one of
  them, and by another position is refused (`NotTheDecider`). In a design, `decides` links
  marked `any_of: true` to one class in one scope and of one mode count as one decider for
  `class_with_two_deciders`; `any_of` on another link is `bad_value`. `org.design` holds
  `any_of` on a link and adds a second such link of the scope.
- A decision asks for advice, and a seat may be held by an outside organization.
  `org.decision`: a consultation (`ConsultOnDecision`, event `DecisionConsulted`; id
  `org.shared.ConsultationId`) asks the holder of one seat for advice on an open decision
  (`DecisionNotOpen` otherwise), and `GiveAdvice` (event `AdviceGiven`) records the answer
  once (`ConsultationStateConflict`); view `Consultations`. A party outside the organization is
  asked through the seat it holds. In a design, a position takes `outside`, the relationship
  part of the organization that holds the seat, and a `consulted` link may run from a
  relationship part to a decision class. One more synthesized scenario fails for the known
  cause of `DecideDecision` (`ESS-CF-OUTCOME` beside `ESS-SYNTH-008`) and is listed; the
  authored scenario reaches the outcome.

## [0.6.0] - 2026-11-29

- `orgspec render <design.yaml>... --out <dir>` draws designs kept anywhere into a static site
  (G46): one page per design with its parts and links as an inline SVG graph in a fixed layout
  (unit tree, positions beside their unit, then roles, decisions, offerings, other parts),
  positions coloured by `held_by` (human, agent, mixed, service), the findings of the check and
  the exceptions valid on `--today` marked on the parts and links they name, and the KPI
  catalogue of the design's types. `--transition <change.json>` (the output of
  `orgspec change --json`) adds one page per step with the moves of the step highlighted and a
  step slider; `--simulate` adds the decision and work readings of `orgspec simulate` side by
  side; `--type-path` and `--assignments` are read as `orgspec check` reads them. The pages load
  nothing from elsewhere, name no URL and no path (a path given on the command line is taken out
  of the checker's messages too), and the same inputs give the same bytes. A page an earlier
  render left in `--out` is removed; other files there stay.
  `orgspec simulate` output is unchanged.
- `orgspec simulate` runs a work load beside the decision route (`orgspec_sim::work`): work
  items arrive at each process, seeded and the same for a process of one name in every design,
  and take its steps at the positions that play each step's role, with their seats and the
  profile of their `held_by` (handling share, wrong handlings done again, hours). A step at
  another position is a hand-off; an item that waits past a position's `escalates` `after`
  moves along the link. A second table, and `work` per design in `--json`, reads throughput,
  backlog, lead time (median and p90) and escalation rate per design, unit and role. New flags
  `--items-per-day` (default 24; 0 runs no work and prints the decision table alone) and
  `--step-minutes` (default 30). The decision readings are unchanged.

## [0.5.0] - 2026-11-29

- `org.membership`: an invitation may go to an address before its party is registered
  (`InviteAddress`, event `AddressInvited`; `org.membership.Address`, an opaque string). The
  party is bound when the invitation is accepted (`RedeemInvitation`, events
  `InvitationAccepted` and `MemberJoined`); a second acceptance is refused
  (`InvitationAlreadyAccepted`), and so is accepting an invitation that names its party
  (`NotInvitedByAddress`). Joining an invitation to an address is not refused (`ESS-SYNTH-003`);
  the KPI `member_without_party` counts it. A membership's `party_id` is optional, and so is
  `party_id` in `MemberJoined`, `MembershipEnded` and the views. The view `MembershipsOfParty`
  is withdrawn (a filter on an optional field: `ESS-SYNTH-005`, `ESS-CF-TARGET`); read
  `Memberships` and filter by `party_id`.
- `org.membership`: a second membership of one party in one organization, while the first has
  not ended, is refused (`MembershipAlreadyOpen`). An accepted invitation to an address is not
  refused (`ESS-COMMAND-009`); the KPI `membership_open_twice` counts it.
- `org.membership`, `org.unit` and `org.role` refuse creation in a suspended organization
  (`OrganizationSuspended`); `org.membership` now also refuses it in a dissolved one
  (`OrganizationDissolved`), as unit and role did.
- `org.role`: a role name taken by another role of the same organization is not refused. The
  guard validates and costs the suite about 100 synthesized scenarios (`ESS-SYNTH-004`); a
  rename is `ESS-COMMAND-009`. The block carries an `# UNMAPPED:` note, and the KPI
  `role_name_taken_twice` counts it.

- KPIs of a type take `owner`, a selector of positions (`block: position` when it names no
  block). Its kinds and keys are checked like a rule's. Structural rule `kpi_without_owner`
  refuses a design in which the owner matches no position; `orgspec check --json` lists the
  matching positions of each owned KPI under `owners`. The type `open-source-project` names the
  maintainer as owner of `contributions_accepted_share`.
- KPIs of a type take `baseline: unmeasured` and a stage, `status` (`draft`, `report`,
  `enforce`) with `since`, a date. Each of `status` and `since` needs the other; a status that
  contradicts `mode` and `enforce_from` cannot be read, and neither can `tolerance` or
  `status: enforce` beside an unmeasured baseline. `enforce_from` is now read as a calendar
  date, like `since`.
- `org.organization`: a state `WindingDown` between operating and dissolved. An organization is
  wound down from Forming, Operating or Suspended (`WindDownOrganization`, event
  `OrganizationWindingDown`, field `winding_down_at`) and dissolved only while it winds down;
  `DissolveOrganization` from any other state, a dissolved one included, is refused with
  `NotWindingDown` (outcome `not-winding-down`, was `wrong-state` with
  `OrganizationStateConflict`). A dissolve straight from Forming, Operating or Suspended, which
  0.3.0 accepted, is now refused.
- `org.organization`: an optional `founded_by`, the party that asked for the founding, on the
  organization, on `FoundOrganization`, on `OrganizationFounded` and in the `Organizations`
  view. A founder that does not exist is refused (`FounderNotFound`).
- `held_by: service`: a position may be held by a service, a system that follows fixed rules.
  The checker accepts it in a design and as a field a kind fixes. `agent_without_accountable_human`
  holds a service as it holds an agent; a service's seats are no `agent_seats`; a selector
  matches it only when it names `service` (`held_by: [agent, mixed]` does not), and the rules of
  `agent-operated` do not pick it. `orgspec simulate` gives a deciding service its own profile
  (10 % of the handling time, 10 wrong in 1000, 24 h). The enumeration moves to
  `org.shared.HeldBy` (was `org.design.HeldBy`), with `Service`; `org.design` refuses a commit
  with a service-held position that answers to nobody. `org.position` holds `held_by` (on
  `EstablishPosition`, `PositionEstablished` and its views; none reads as Human) and changes it
  with `SetHeldBy` (event `HeldBySet`).

## [0.4.0] - 2026-11-29

- `defaults` take `direction: in`: the default adds a link from the part matching `from` into
  each selected part that has no such link ending there. `direction: out` stays the default and
  names the other end under `to`.
- Selector key `in_kind`: picks a part whose `in` names a unit of that kind or of a kind that
  refines it. A kind that is no kind of a unit is refused (`unknown_kind`).
- Rule form `value` over links: with `carries` (and optionally `from` and `to`) in place of
  `each`, it holds `after`, `limit` or `mode` of every link it picks; a violation names the
  link.
- KPIs of a type take `direction: none` with `beside`, the KPI of the set the measure is read
  beside; `beside` is checked like `inputs` and `guardrails` (`unknown_kpi`,
  `kpi_links_itself`).
- A forum's `convenes` takes one part or a list, each the organization, a unit or a position,
  and a forum that convenes a part is reached: one that settles no class only informs and is no
  longer refused as `unreachable_parts`. A `parts` rule with `per` counts a forum of several
  units in each. `org.forum`: `convenes` is a list of `Convened` (organization, unit or
  position), and a forum of none of them is refused (`NobodyConvened`).
- A forum convenes parties outside the organization beside its own parts: `outside` lists
  relationship parts in a design, and `org.forum` holds `outside` (relationship ids; one named
  twice is refused, `DuplicateOutsideParty`). A design names an outside party as a
  `relationship` part, by its tie, never by who it is.
- An escalation level may be a party outside the organization: `org.escalation.PathLevel`
  holds `asks`, a position or a relationship (was `position_id`), and `escalation_dead_end`
  takes a chain that ends at a relationship part as ended.
- Scope of one outside relationship: a `decides` link and a policy part take a relationship part
  as `scope` beside a unit, and an assignment of `orgspec-assignments/1` takes an optional
  `scope` that names a relationship part (`unknown_assignment` otherwise). `org.design.AddLink`
  takes a relationship part as scope; its error `ScopeNotUnit` is now
  `ScopeNotUnitOrRelationship` (outcome `scope-not-unit-or-relationship`). `org.relationship`
  holds a scope of an assignment, a decision right or a policy to one relationship
  (`ScopeAssignment`, `ScopeDecisionRight`, `ScopePolicy`, `LiftScope`, view
  `ScopesOfRelationship`).
- `org.decision`: a decision right may name an `approver`. A taken decision under it waits for
  a sign-off (`RequestSignOff`; Pending, Approved, Declined), which only the approver gives
  (`ApproveDecision`) or refuses (`DeclineDecision`); any other position is refused
  (`NotTheApprover`). View `SignOffsAwaiting`.
- `org.assignment`: a rotation passes a position among a pool of members, one period each, in
  the pool's order (`StartRotation`, `EndRotation`). Each turn is a handover to a member of the
  pool that only that member acknowledges (`HandOver`, `AcknowledgeHandover`,
  `NotTheNextHolder`); view `UnacknowledgedHandovers`.

## [0.3.0] - 2026-11-29

- Block `initiative` (`org.initiative`, layer 6): a bounded effort that moves a committed goal,
  with a budget and a period that ends; opened, re-budgeted while open, and delivered or
  stopped. Three KPIs in the catalogue.
- Block `capacity` (`org.capacity`, layer 7): the hours a position's holders have for a period
  and their allocations to an initiative or to running work. An allocation whose stated running
  total is above the capacity's hours is refused (`OverAllocated`). Three KPIs in the catalogue.
- `org.change`: a move names the initiative that carries it and the capacity it needs, with the
  hours (`initiative_id`, `capacity_id`, `needs_hours` on `ListMove`, the move, `MoveListed`
  and the `Moves` view). The KPI `change_moves_carried_share` reads them.
- Selector key `border: true|false`: picks the parts the design's `border` lists, or those it
  does not. It works in every selector, `forbid` and `value` included.
- Rule form `steps` (`each`, `first`, `then`): in every matched process, each step matching
  `then` has a step matching `first` before it. A step matcher reads `activity`, `role` and
  `role_kind`.
- A design lists dated `exceptions` from rules of its types (`rule`, `subject`, `reason`,
  `expires`). A violation an unexpired exception covers is excepted: listed, not gated, and
  counted in the summary line and under `excepted` in `--json`. An expired exception counts as
  none. Structural rule `unknown_exception` refuses one that names no rule of the types or no
  part, link or organization. `orgspec check --today` and `orgspec change --today` set the day.
- `orgspec change --accept <file>`: orders the moves of a design that already breaks rules. The
  file is the JSON `orgspec check --json` prints for the first design; a violation is matched
  by rule and subject. No step may add a violation beyond the accepted ones, and an accepted
  violation a step took away may not come back; the step that adds one is named. An order lists
  the accepted violations the last design keeps (`kept:`, `kept` in `--json`).
- `orgspec simulate` reads `seats` and `held_by` of the deciding part. Seats decide in
  parallel; each holder kind has a default behaviour profile (handling time, wrong decisions
  in 1000, working hours): human 100 %, 50, 8 h from 09:00; agent 25 %, 100, 24 h; mixed
  50 %, 20, 12 h from 07:00. A wrong decision goes back into the queue and is decided again.
  New rows `held_by`, `seats` and `reworked`; `--json` adds `held_by`, `seats`, `profile` and
  `reworked`. Readings of a human decider change: it now works its hours and errs, so the
  readings of earlier versions differ. A holder kind without a profile, or seats outside 1 to
  100, is refused by name (exit 2). The example pages keep one seat that is always present
  and never wrong.

## [0.2.0] - 2026-11-29

- Block `change` (`org.change`): a reorganization as the typed moves between two revisions of
  one design (add or remove a part or a link, re-home a part, change who holds a position, set a
  field, re-link a link, put a part on the border or take it off), each in a step; a change is
  ordered, or blocked by a named rule. Three KPIs in the catalogue.
- `orgspec change <from> <to>` prints those moves in steps such that every design between the
  two passes `orgspec check` under the design's types, or exits 1 and names the rule and the
  move that block. The search checks at most 10000 designs; `--json` prints one object.
- Block `grant` (`org.grant`): a membership or a position is given an action on a resource,
  reviewed and revoked. The KPI catalogue counts grants still open after their membership ended.
- `orgspec check --assignments <file>` reads who holds which position
  (`orgspec-assignments/1`). Rule form `holders` (`each`, `min`, `max`, `distinct_from`)
  separates duties by holder; structural rule `unknown_assignment`.
- Rule form `chain`: every chain of a link from a selected part ends at a part matching `ends`.
  Type `agent-operated` adds `agent_escalation_ends_at_human`.
- A forum, a channel and a decision class have at most one accountable position.
  `org.responsibility` answers for forums, channels, escalation paths and decision classes;
  `org.kpi` holds the position that answers for a KPI.
- KPI objectives: a type KPI takes `window`, `aggregation`, `min_samples`, `operator`,
  `baseline`, `tolerance`, `mode`, `enforce_from`, `inputs` and `guardrails`; `org.kpi` holds an
  objective whose baseline may not fall back past its floor, enforced under a reviewing forum.

- `orgspec simulate <design>...` runs the decision-queue model of the example pages on two or
  more designs under one load and prints one column per design and one row per KPI (arrived,
  completed, pending, mean wait, median decision latency); `--json` prints one object. Each
  design runs the route its page opens with, or the first class `--decision` names that it
  has; `--requests-per-day`, `--handling-minutes`, `--days` and `--seed` set the load. One
  seed gives the same bytes. A design without a decision route is refused by name (exit 2).

- Example pages can run decision experiments. Compare the baseline and each variant
  under the same load, plot their daily KPIs and inspect the whole-run median latency.

- The eight public example designs include a browser simulation of their decision
  queues. Watch daily throughput, backlog and median decision latency update as the
  run advances. Pause, step through a day or finish the run to inspect the results.

- The public site uses the same Docusaurus product page, theme and documentation
  sidebar as agenticspec. Links shipped in the 0.1.0 downloads still reach their pages.

## [0.1.0] - 2026-11-29

- The public documentation site includes a binary installation guide and a sidebar for
  browsing the building blocks, organization types, example designs and KPIs.
- Prebuilt CLI archives include the checker, public types and example designs. A SHA-256
  manifest covers the six Linux, macOS and Windows downloads.
- Building blocks of an organization as one ESS system (`blocks/`, system `org`): 30 domains in
  13 layers, with a layer check and its negative fixtures.
- Design documents: `design/building-blocks.md`, `design/organization-types.md`.
- Formats `orgspec-organization/1` (a design) and `orgspec-type/1` (an organization type).
- The checker `orgspec check` and `orgspec type check` (`crates/orgspec`).
- Public types: `agent-operated`, `product-company`, `regulated`, `professional-services`,
  `cooperative`, `open-source-project`.
- Eight invented example designs and one refused design per rule (`organizations/`).
- KPI catalogue (`kpis/catalogue.yaml`, format `orgspec-kpis/1`).
- `scripts/check-public.sh`: refuses home paths, e-mail addresses, IP addresses, types and
  designs without `origin: invented`, and terms of a deny list kept outside the repository.
- Conformance of the blocks on the ESS interpreter (`scripts/check-blocks-conform.sh`), with 28
  hand-written scenarios and a list of the synthesized scenarios known to fail
  (`blocks/known-failing.txt`).
- The test step runs under cargo-nextest: a test is killed at 60 s, the step fails over 120 s.
- CI: `.github/workflows/gate.yml` runs `task check`; a pull request that changes only planning
  or prose files passes without it (`scripts/planning-only.sh`).
  `.github/workflows/shared-gates.yml` runs the organization's shared source gates.
- Removed: the manifest of an external viewer at the repository root and the checker subcommand
  that answered that viewer's protocol. orgspec knows no viewer; a viewer keeps its own manifest
  of orgspec and reads `orgspec check --json`.
