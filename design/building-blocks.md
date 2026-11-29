# orgspec: building blocks of an organization (draft 1, 2026-11-27)

Status: first wave. Built: the blocks in `blocks/`, the checker in `crates/orgspec/`, six public
types, eight example designs and the KPI catalogue. Not built: steps 4 to 8 of the build order at
the end.

## What it is

- A specification, written in ESS, of what an organization consists of.
- It declares building blocks: party, organization, unit, role, position, decision right, goal,
  offering, process, forum and the rest of the list below.
- Each block is a contract: the commands it accepts, the events it emits, the views it serves.
- An organization design is a document that composes blocks into one concrete organization.
- A design is checked against the specification before anybody is moved.
- A design is simulated, and the run is scored with KPIs.
- A search changes the design and keeps the variant with the better score.
- A system that implements a block (a directory, a planning tool, an approval service) proves it
  against the block's contract.
- An organization type narrows the blocks for one kind of organization. It is described in
  `design/organization-types.md`.

It is the sibling of agenticspec, which does the same for agentic development. agenticspec says
how agents, models, tools and channels are composed into an architecture. orgspec says who
exists, how the whole is divided, who may decide, who answers for what and how work crosses the
divisions. The two meet at the party: see "Where it meets agenticspec".

## First principles

An organization exists when more than one party pursues something together for longer than one
task. Then six questions have to be answered, by a rule or by habit. Each block is the answer to
a part of one question.

1. **Who is it, and who is in it?** A boundary and members that change while it persists:
   `party`, `organization`, `membership`.
2. **How is the whole divided?** Nobody does everything, so the whole is cut into groups and
   seats: `unit`, `role`, `position`, `assignment`, `competence`.
3. **Who may decide what?** Division creates the question who settles what: `decision`,
   `delegation`, `policy`, `grant`.
4. **What is it for, and for whom?** What it gives to parties outside it, and what it wants to
   be true: `offering`, `relationship`, `goal`, `initiative`.
5. **How does work cross the divisions?** Every cut made in question 2 is a seam that work must
   cross: `process`, `work`, `agreement`, `forum`, `channel`, `escalation`.
6. **What does it spend, and how does it know it works?** `asset`, `budget`, `capacity`,
   `responsibility`, `risk`, `obligation`, and the KPIs.

Three statements follow from the questions and hold in every block:

- **A seat is not a person.** A position exists while it is vacant; an assignment puts a member
  in it. Responsibility, decision rights and reporting lines attach to positions, so they
  survive a change of holder.
- **Accountability is recorded in one place.** No block carries an `owner` field. Who answers
  for an offering, an asset, a goal, a process, a policy, a budget or an agreement is a row of
  `responsibility`. So "who owns what" is one view and "what has no owner" is one KPI.
- **Every chain ends at a human.** A position may be held by an agent. The assignment of an
  agent names the position that answers for it, and that chain ends at a position held by a
  human. agenticspec states the same for a delegation.

## Three levels, two sources

```text
blocks ──────▶ design ──────▶ run ──────▶ KPIs
(spec, ESS)    (one document)  (events)    (numbers, gates)

   organization type ──▶ narrows the blocks for one kind of organization

                 simulated run ──┐
                                 ├──▶ one event vocabulary ──▶ the same KPIs
                 observed run  ──┘
```

- **Blocks**: types. What a position is, what a decision right is, what may name what.
- **Design**: an instance. Which units, which positions, who decides what, how often a forum
  meets.
- **Run**: what happened over time, as commands and events: requests, hand-offs, decisions.
- A **simulated run** comes from the specification, a design and a behaviour profile.
- An **observed run** comes from a real organization's records, lifted into the same events.
- Both produce the same events, so one KPI definition scores both.
- An **observed design** is a design document lifted from a real organization's records. Every
  lifted field carries its attribution: known, inferred or not recorded.

## The blocks

One domain per block, one directory per layer. Dependencies point down only:
`scripts/check-layers.sh` reads `ess specify compile` output and refuses a dependency on a higher
layer, a cycle between domains of one layer, and a domain outside a layer directory. A dependency
is a type of another domain, the identifier of another domain's entity (an identifier in `shared`
counts for the domain whose entity it identifies), or a relation. Its negative fixtures must fail.

When a lower block would name a higher one, the edge is turned around: the higher block holds
the identifier of the lower one. A unit does not list its positions; a position names its unit.
An offering does not name its accountable position; a responsibility names both.

The field name `kind` is reserved. On a unit, a role, an offering, an asset, a process, a work
item and a forum it holds the name an organization type gives (`org.shared.KindName`); the block
stores it and never branches on it. A block's own enumeration has another name: a unit's
`nature` and `basis`, an asset's `class`, a relationship's `tie`, a channel's `form`, a policy's
`category`, a step's `activity`. The one exception is `party.kind`, which mirrors
`agentic.principal`; a party lies outside every organization, so no type names its kind.

Each line: the block and what it is from first principles.

### 0 foundation

- `shared`: identifiers of every entity; the kind of a party; attribution (known, inferred, not
  recorded); audience; level; money; a share; a period; the kind name an organization type gives.

### 1 party

- `party`: who can act and answer for it. A human, an agent, an organization, a service. A party
  exists outside any organization; the same party can be a member of two.
- `organization`: the bounded whole. A name, a purpose, a form, an optional parent organization.
  It is itself a party, so it can be a customer, a supplier or a member of another organization.
  It may name the party that asked for its founding (`founded_by`, optional; one that does not
  exist is refused, `FounderNotFound`). Forming, operating, suspended, winding down, dissolved:
  an organization is wound down (`WindDownOrganization`, event `OrganizationWindingDown`) from
  any state before it, and dissolved only while it winds down; a dissolve from any other state,
  a dissolved one included, is refused (`NotWindingDown`). Nothing takes a winding-down
  organization back to operating.

### 2 structure

- `unit`: a grouping inside an organization. It has a nature (line, governing, community,
  temporary) and a basis of grouping (function, offering, market, region, process, project). A
  board is a governing unit. Units form a tree.
- `role`: a named bundle of expectations: a purpose and what its holder is expected to do. A
  role belongs to the organization, not to a unit, so two units can use it. That its name is
  unique among the roles of the organization that are not retired is a KPI
  (`role_name_taken_twice`), not a guard; see "What ESS lacks here".
- Membership, unit and role are not created in an organization that is suspended
  (`OrganizationSuspended`) or dissolved (`OrganizationDissolved`); a resumed one creates them
  again.
- `position`: a seat in a unit that plays a role, with a number of seats and the position it
  reports to. It exists while vacant. It says what holds its seats (`held_by`: humans, agents,
  both or a service; none reads as humans), never who, and `SetHeldBy` changes that.

### 3 people

- `membership`: a party belongs to an organization on a basis (employed, contracted, volunteer,
  owner, operated agent, seconded). Invited, active, suspended, ended. A party holds one open
  membership of an organization at a time (`MembershipAlreadyOpen`). An invitation may go to an
  address (an opaque string) before the party is registered; the party is bound when the
  invitation is accepted (`RedeemInvitation`), and an invitation is accepted once
  (`InvitationAlreadyAccepted`). Until then the membership names no party, so `party_id` is
  optional; a reader of the memberships of one party filters `Memberships`.
- `assignment`: a member holds a position, with a share of its time and a period. An agent's
  assignment names the position that answers for it. A rotation passes one position among a
  pool of members, one period each, in the order the pool lists them; each change of holder is
  a handover that the next holder, and only that member, acknowledges. The handovers not yet
  acknowledged are a view (`UnacknowledgedHandovers`).
- `competence`: a skill, the level a party has it at, and the level a role requires.

### 4 authority

- `decision`: a class of decisions (spend, hire, price, release), the right to take it (who:
  a position, a body or any one of several positions; in which unit's scope; in which mode:
  sole, advice, consent, majority, unanimous), and the
  record of a decision taken: the options, the one chosen, who decided, what it supersedes. A
  right may name an approver: a decision taken under it waits for a sign-off (pending, approved
  or declined), and an approval or a refusal by any other position is refused
  (`NotTheApprover`). A reversible class may name a default wait: how long a decision of the
  class waits for its decider before its default option is taken. Whether a default may be
  taken still needs a reversible class; the wait says when. An irreversible class with a wait
  is refused (`DefaultWaitOnIrreversibleClass`). A decision asks for advice before it is
  taken: a consultation names the seat asked and records its answer once. A party outside the
  organization is asked through the seat it holds; the relationship lies in a higher layer,
  so a design, not this block, names it.
- `delegation`: a position passes a decision class to another position, with a limit and an
  end. A delegation never exceeds what the delegating position holds.
- `policy`: a statement that binds a scope: a rule, a principle or a standard. Adopted by a
  decision, in force until retired. A waiver exempts one unit or position until a date.
- `grant`: a membership or a position may perform an action on a resource, both in the
  organization's own words, until the grant is revoked; it is reviewed at an interval. A decision
  right covers a class of decisions in a unit's scope; a grant covers an action on a resource. A
  grant names a membership or a position, never a party, and goes to a membership only while it
  is active. That a grant is revoked before its membership ends is a KPI, not a guard: the
  membership block lies below and does not see grants.

### 5 value

- `offering`: what the organization gives to a party outside it, or to its own units: a
  product, a service, a programme.
- `relationship`: a party outside the organization and the kind of tie: customer, supplier,
  partner, regulator, funder, beneficiary. An engagement says which offering the party takes.
  A scope limits one assignment, one decision right or one policy to one relationship: a seller
  for one customer, a price right for one customer, payment terms for one supplier. The three
  lie in lower layers, so the relationship holds the scope.
  A relationship is assessed (`AssessRelationship`): healthy, at risk or unhappy, with the
  evidence for it. Each assessment is an event (`RelationshipAssessed`); the row keeps the latest,
  which the view `LatestAssessment` shows. An ended relationship is not assessed.

### 6 direction

- `goal`: what the organization wants to be true by a date. A goal tree with key results: a
  measure, a baseline, a target, a current value.
- `initiative`: a bounded effort that moves a committed goal, with a budget (an amount of its
  own) and a period that ends. It is opened, re-budgeted while open, and delivered or stopped.

### 7 resources

- `asset`: what the organization has and must keep: physical, digital, information, financial,
  intangible. With a criticality.
- `budget`: an amount given to a unit for a period, optionally for a goal, approved by a
  decision, with its spend.
- `capacity`: the hours a position's holders have for a period, and their allocations: to an
  initiative, or to the position's running work. A capacity belongs to the seat, not to a
  person. An allocation carries the running total of the capacity's active allocations, and a
  total above the hours is refused.

### 8 work

- `process`: the way a kind of work is done: steps in order, each performed by a role. A step
  is doing, deciding, reviewing or waiting.
- `work`: demand and its fulfilment. A request from a relationship or a unit, a work item at a
  position, a hand-off between positions, a commitment with a due date that is kept, broken or
  renegotiated. A finished work item may be reopened (`ReopenWorkItem`, event
  `WorkItemReopened`): it is Open again at its position. An output of a work item (a quote, a
  report) leaves the organization only when a position approved it as it stands: sending a
  Drafted output is refused (`OutputNotApproved`), and a change of an Approved output voids
  the approval (event `OutputApprovalVoided`), so the changed output is approved again before
  it is sent.
- `agreement`: what one unit provides to another unit or to a relationship, with terms: a
  measure and a target. An agreement is the contract at a seam.

### 9 coordination

- `forum`: a recurring meeting of parts of the organization (the whole of it, units, positions)
  and of parties outside it, each by its relationship, with a purpose, a cadence and the decision
  classes it may settle. A forum that settles none only informs. A meeting is one occurrence.
- `channel`: a path for messages between positions and units, with an audience (restricted,
  internal, external).
- `escalation`: what happens when a work item or a decision is stuck: a path of levels, each a
  position or a party outside the organization (by its relationship: an arbiter, a regulator),
  each with a time limit, and the record of one escalation moving along it. A level may ask
  whoever holds the stuck subject at that moment (`asks: {kind: Holder, value: Current}`) and
  may name the channel it is reached through (`via`); one seat may be asked again at a later
  level, through another channel. An escalation may be raised at the request of a party
  outside the organization (`requested_by`, its relationship), and a resolved one is reopened
  at the level that resolved it (`Reopen`, event `EscalationReopened`).

### 10 control

- `responsibility`: who answers for what. A position is accountable for, responsible for,
  consulted on or informed about a subject. The subject is an offering, an asset, a goal, a
  process, a policy, a budget, an agreement, a relationship, a unit, a risk, an obligation, a
  forum, a channel, an escalation path or a decision class.
  Accountability is an entity of its own, keyed by the subject, so a second accountable
  position for one subject cannot be recorded; it is held or vacant, and a vacant row is the
  record that nobody answers. The other three duties are rows beside it.
- `risk`: what could go wrong with a subject, how likely, how bad, and the treatment.
- `obligation`: a duty from outside (a law, a contract, a standard) and the control that meets
  it, with its evidence. An obligation may be knowingly not complied with: the outcome
  `NonComplianceAccepted` (`AcceptNonCompliance`) names the decision not to comply and the
  consequence it accepts, and is refused without a decision on record and taken
  (`NonComplianceWithoutDecision`). The organization may comply again (met) or the obligation
  may stop applying. A policy control meets one of the organization's own policies the same
  way, with no obligation behind it (`SetPolicyControl`, `RecordPolicyEvidence`,
  `RetirePolicyControl`, view `ControlsOfPolicy`); a policy that is unknown or retired takes
  none.

### 11 composition

- `type`: an organization type as data: the kinds it names, the parts it requires and the rules
  it adds. See `design/organization-types.md`.
- `design`: the composed organization. Parts (instances of blocks), links (reports to,
  accountable for, decides, hands off to, escalates to), a border (the positions a party outside
  reaches), revisions. A revision is put under the type revisions it is checked against, so two
  revisions of one design can sit under two revisions of a type.
- `change`: a reorganization as the moves between two revisions of one design: add or remove a
  part, re-home a part (its `in`), change who holds a position (`held_by`), set another field
  of a part, add or remove a link, re-link a link to another target, put a part on the border or
  take it off. Each move is taken in a step; a change is ordered when every design between two
  steps passes the rules, and blocked, with the rule and the move, when no order exists. A move
  names the initiative that carries it and the capacity it needs: a capacity and the hours it
  takes from it. See "A change between two revisions".

`org.design` holds the rules of one link or one part where the link or part is added: a link to
an unknown part, a second accountable, a second decider, an accountable that is no position, a
decider that is not allowed, demand without an offering, a part that reports to itself, a border
entry without a part. Commit refuses what is missing: an empty design, a unit or position placed
nowhere, a subject without an accountable position, a class without a decider, an agent position
that answers to nobody, a delegation without the right. `orgspec check` reads the same rules
over a whole document at once and reports all of them; the rules over a chain (cycles, the cover
of a unit, the limit of a delegation, reachability) are held by `orgspec check` alone.

### 12 evaluation

- `kpi`: a KPI as data. Name, unit, the events it reads, the block it belongs to, and its
  direction per posture (explore, scale, operate). An objective says how a KPI is read and held: a
  window, an aggregation, a minimum number of readings, a target with an operator and its status,
  a baseline with the floor it may not fall back past (the floor only moves the way the KPI
  improves), and a mode, report or enforce; enforcing names the forum that reviews it. One KPI
  is an input or a guardrail of another. The position that answers for a KPI is held here,
  because `responsibility` lies below this layer.
- `experiment`: a design, a load, a behaviour profile, faults, a search, and the result.

### Planned blocks

Each fits a layer without an upward dependency. They follow the first wave.

- `capability` (7): what the organization can do, independent of who does it, with a maturity.
- `reward` (4): what the organization pays or recognises, and for what.
- `review` (10): an audit or retrospective, its findings and the corrective actions.

## A block is a contract

- Commands, events, views and errors in ESS (`ess/37`).
- Guards carry the rules. Examples:
  - a second accountable position for one subject is refused;
  - a delegation with a limit above the delegating position's is refused;
  - a decision by a position without the right is refused;
  - an agent's assignment without a position that answers for it is refused;
  - a reporting line that closes a cycle is refused.
- Refusals are named errors, never a silent fallback.
- Default deny: no right, no decision; no link, no reach.

## How another repository uses a block

ESS (0.99.2) has no import between specifications. A consumer copies a block's types into its
own domain and proves the copy by digest (`ess-composition`). Its component declares the role it
plays: a directory service plays `party` and `membership`, a planning tool plays `goal` and
`work`, an approval service plays `decision`. The block's conformance suite then runs against
the consumer's implementation.

## Where it meets agenticspec

- `org.party` is `agentic.principal`: the same identity. A party of kind agent is an agent of an
  agentic architecture.
- `org.delegation` is the organizational source of an `agentic.delegation`: an agent acts for a
  principal because a position passed it a decision class.
- A position held by an agent is realised by a part of an agentic architecture. The design
  names the architecture; it does not describe it.
- `org.decision` is where an `agentic.question` ends when it needs a human: the decision right
  says which position answers.
- `org.work` hands a work item to a position; when the holder is an agent, the item becomes an
  `agentic.work` task.
- KPIs join at the party: the wait on a decider in orgspec is the owner wait in agenticspec.

Neither specification copies the other. The mapping is by identifier and is proved with
`ess-composition`, as for any consumer.

## Where it meets other Beyond10x specifications

Several public repositories already declare a part of an organization for their own purpose.
orgspec does not replace them. Each can play the block named here, and its implementation can
be held to the block's conformance suite.

- `mandate` declares an organization, a membership, a flat team, a delegation that is not
  passed on, an approval and a grant: it can play `organization`, `membership` and `delegation`.
- `runbook` declares a decision request with options, a recommendation, a default on silence,
  a holder and an escalation: it can play `decision`.
- `conductor` and `control-plane` declare a goal and an assignment of work: `goal`, `work`.
- `agency` declares a team, a workforce and a work item: `unit`, `position`, `work`.
- `inbox` declares a message between sessions: `channel`.
- `weft` declares a tenant, an account, a role binding and a budget: `organization`, `budget`.
- `canon` declares a protocol between parties: `agreement`.
- The planning profiles of `aep` extend one another under the rule that an extension only makes
  completion harder. Organization types follow the same rule.

What none of them declares, and orgspec adds: a tree of units, a position apart from its
holder, accountability as a record, a decision right as an entity, key results, a forum with a
cadence, a relationship to a customer or a supplier, a skill of a party, and an organization
type.

## An organization design document

Format `orgspec-organization/1`. Parts and links, the form agenticspec uses for an architecture,
so one renderer and one search serve both. Example: a product studio
(`organizations/studio.yaml`, shortened).

```yaml
format: orgspec-organization/1
organization: studio
type: base
parts:
  studio:   { block: organization, form: company }
  founders: { block: unit, nature: governing, in: studio }
  build:    { block: unit, nature: line, basis: offering, in: studio }
  lead_role:  { block: role }
  maker_role: { block: role }
  lead:     { block: position, in: build, role: lead_role, held_by: human }
  maker:    { block: position, in: build, role: maker_role,
              seats: { value: 4, vary: { min: 2, max: 8 } },
              held_by: mixed, agent_share: { value: 0.5, vary: [0, 0.25, 0.5, 0.75] } }
  app:      { block: offering }
  users:    { block: relationship, tie: customer }
  spend:    { block: decision_class }
  priority: { block: decision_class }
  weekly:   { block: forum, convenes: build, every: { value: 7d, vary: [1d, 7d, 14d] } }
links:
  - { from: maker,   to: lead,     carries: reports_to }
  - { from: maker,   to: lead,     carries: answers_to }
  - { from: lead,    to: founders, carries: reports_to }
  - { from: lead,    to: app,      carries: accountable }
  - { from: maker,   to: app,      carries: responsible }
  - { from: users,   to: app,      carries: demand }
  - { from: lead,    to: priority, carries: decides, mode: sole }
  - { from: founders, to: spend,   carries: decides, mode: consent }
  - { from: founders, to: lead,    carries: delegates, class: spend, limit: 5000 }
  - { from: maker,   to: lead,     carries: escalates, after: 2d }
  - { from: weekly,  to: priority, carries: settles }
border: [lead]
```

- Every part names its `block`: `organization`, `unit`, `role`, `position`, `decision_class`,
  `policy`, `offering`, `relationship`, `goal`, `asset`, `budget`, `process`, `agreement`,
  `forum`, `channel`, `risk` or `obligation`. A part's other fields are the block's own
  dimensions, and the attributes its kind declares.
- `type` is one type name or a list. `origin: invented` marks a document that describes no real
  organization.
- `kind` on a part is a kind of the design's type. Type `base` declares none.
- `in` places a unit in an organization or a unit, and a position in a unit. `role` names the
  role part a position plays. `convenes` names what a forum convenes of the organization: one
  part or a list of parts, each the organization, a unit or a position. `outside` lists the
  parties outside the organization the forum convenes beside them, as relationship parts. A
  forum that settles no class only informs: `weekly: { block: forum, convenes: [build, ops],
  outside: [users], every: 7d }` with no `settles` link is valid.
- `held_by` is `human` (the default), `agent`, `mixed` or `service`; `agent_share` is the share
  of seats agents hold. A service is a system that follows fixed rules and does not judge (a
  scale, a payment run, a scheduler): neither a human nor an agent. How each rule reads it is
  listed under "What reads `held_by`" below. A design names no party: who holds a seat is an
  assignment, a separate document.
  A party outside the organization is a `relationship` part, written by the kind of its tie
  (`tie: regulator`), never by who it is. A forum's `outside` and the end of an escalation name
  such a part. A position's `outside` names the relationship part of the organization that
  holds the seat (a bookkeeper's seat an accounting firm holds): the seat is ours, its holder
  is not. A `consulted` link from a relationship part to a decision class says that a
  decision of the class asks that party for advice.
- What a link carries: `reports_to`, `answers_to`, `accountable`, `responsible`, `consulted`,
  `informed`, `decides`, `delegates`, `settles`, `demand`, `serves`, `hands_off`, `escalates`,
  `funds`, and the links the design's type adds.
- Other fields of a link: `scope` (the unit or the relationship part a decision right is
  limited to), `class` (the
  decision class a delegation passes), `limit` (an amount), `mode` (`sole`, `advice`, `consent`,
  `majority`, `unanimous`), `after` (a duration), `via` (the channel part it runs through) and
  `any_of` (`true` on a `decides` link: the part is one of several that each may decide the
  class in the scope; on any other link it is `bad_value`).
  On an `escalates` link `after` is the wait before that level is asked and `via` the channel
  it is asked through. One part may escalate to the same seat more than once, each link with
  its own `after` and `via`:
  `{ from: maker, to: lead, carries: escalates, via: chat, after: 1h }` and later
  `{ from: maker, to: lead, carries: escalates, via: phone, after: 1d }`.
- `reports_to` ends at a position or at a unit: a lead reports to a board.
- `border` lists the parts a party outside the organization reaches: a position, an external
  channel, an offering.
- `exceptions` lists dated exceptions from rules of the design's types: `rule`, `subject`,
  `reason`, `expires`. See `design/organization-types.md` § "Exceptions".
- A value that a search may change is written `{ value, vary }`. `vary` is a list or
  `{ min, max, step }`.
- A duration is a string with a unit: `90s`, `15m`, `24h`, `7d`.

Fields of a part, per block. Every part also takes `kind`, `summary` and `title`. A name in
brackets is a reference to another part of that block.

- `organization`: `form` (company, public_body, association, cooperative, partnership, project,
  informal), `purpose`, `in` [organization]
- `unit`: `in` [organization, unit], `nature` (line, governing, community, temporary), `basis`
  (function, offering, market, region, process, project), `purpose`
- `role`: `purpose`, `expects`
- `position`: `in` [unit], `role` [role], `seats`, `held_by`, `agent_share`, `answer_delay`,
  `outside` [relationship]
- `decision_class`: `reversible`, `impact` (low, medium, high, critical), `default_wait` (a
  duration: how long a decision of the class waits for its decider before its default option
  is taken; only on a reversible class, else `bad_value`)
- `policy`: `category` (rule, principle, standard), `scope` [organization, unit, relationship]
- `offering`: `audience` (internal, external)
- `relationship`: `tie` (customer, supplier, partner, regulator, funder, beneficiary)
- `goal`: `by`, `parent` [goal], `measure`
- `asset`: `class` (physical, digital, information, financial, intangible), `criticality`
- `budget`: `amount`, `currency`, `period`, `for` [unit]
- `process`: `steps`, each with `name`, `role` [role] and `activity` (do, decide, review, wait)
- `agreement`: `provider` [unit], `consumer` [unit, relationship], `measure`, `target`
- `forum`: `convenes` [organization, unit, position; one or a list], `outside` [relationship;
  one or a list], `every`
- `channel`: `form` (direct, broadcast, queue, record), `audience` (restricted, internal,
  external)
- `risk`: `about` [any], `likelihood`, `impact`, `treatment` (accept, reduce, transfer, avoid)
- `obligation`: `source` (law, contract, standard), `about` [any]

A field outside this list is an attribute; a part may carry it only when its kind declares it.

Checking it:

- The document is lowered to commands of the `design` domain in a fixed order: declare the
  parts, declare the links, commit the revision. The ESS interpreter runs them. The design is
  valid when every command is accepted.
- Until that lowering exists, `orgspec check <design>` applies the structural rules directly.
  It exits 1 and prints one line per refusal. Each rule is also a gate KPI, the count of its
  refusals.

Structural rules of every design, whatever its type:

- `unknown_block`: a part names a block outside the list above.
- `unknown_carries`: a link carries something neither the list above nor the type declares.
- `unknown_link_parts`: a link's `from` or `to` names no part.
- `part_outside_organization`: a unit's `in` names no organization or unit part; a position's
  `in` names no unit part.
- `unknown_role`: a position's `role` names no role part.
- `reporting_cycle`: the `reports_to` links form a cycle.
- `subject_without_accountable`: an offering, asset, goal, process, policy, budget or agreement
  part has no incoming `accountable` link.
- `subject_with_two_accountables`: such a part, or a forum, channel or decision class part, has
  more than one. A forum, a channel and a decision class need no accountable position; a type
  that wants one requires it with a `links` rule.
- `accountable_not_position`: an `accountable` link starts at a part that is not a position.
- `agent_without_accountable_human`: a position held by agents, alone or mixed, or by a service
  has no `answers_to` chain that ends at a position held by humans.
- `class_without_decider`: a decision class part has no incoming `decides` link.
- `class_with_two_deciders`: two `decides` links to one class have the same `scope` (a unit
  part; none means the whole organization). The links of one scope marked `any_of: true` and
  stating one `mode` are one decider: any one of their parts decides. Beside another link of
  the scope, or in two modes, they count as more than one.
- `decider_not_allowed`: a `decides` link starts at a part that is neither a position nor a
  governing unit.
- `delegation_without_right`: a `delegates` link names a `class` that its `from` part neither
  decides nor holds by a delegation.
- `delegation_exceeds_limit`: a `delegates` link has a `limit` above the limit its `from` part
  holds for the class.
- `demand_without_offering`: a `demand` link does not run from a relationship to an offering.
- `escalation_dead_end`: a chain of `escalates` links closes a cycle, or ends at a part that
  decides no class and is no relationship part. A relationship part is a party outside the
  organization (an arbiter, a regulator): an escalation may end there.
- `border_without_part`: `border` names no part.
- `unreachable_parts`: no link, no `in`, `role`, `convenes` or `outside`, and no border entry
  names the part. An organization part is exempt, and so is a forum that convenes a part: it is
  reached through what it convenes, whether or not it settles a class.
- `unknown_assignment`: with an assignments document (`orgspec check --assignments`), an
  assignment names no position part, or its `scope` names no relationship part. See
  `design/organization-types.md` § "Assignments".
- `unknown_exception`: an exception names no rule of the design's types (a structural rule is
  none), or its `subject` names no part, no link and not the organization. See
  `design/organization-types.md` § "Exceptions".
- `kpi_without_owner`: a KPI of the design's types names its `owner`, and no position part of
  the design matches it. The violation names the organization; the message names the KPI. See
  `design/organization-types.md` § "`kpis`".

### What reads `held_by`

Each reader of `held_by` and what it does with `service`:

- `agent_without_accountable_human`, and the commit of `org.design`
  (`AgentWithoutAccountableHuman`, the first link only): a service is held to it as an agent
  is. A position held by a service needs an `answers_to` chain that ends at a position held by
  humans, as `org.assignment` asks a holder of kind Service to name the position that answers
  for it. A chain that ends at another service does not end.
- The measure `agent_seats` of `orgspec check`: a service holds none. Its seats count under
  `seats` and neither as agent seats nor as human ones.
- A selector (`each`, `from`, `to`, `match`, `owner`, `distinct_from`) compares the value:
  `held_by: service` picks positions held by a service, and `held_by: [agent, mixed]` does not
  pick them. A rule of a type that should cover services names `service` in its selector.
- A `value` rule over `field: held_by` compares the value: `one_of: [human]` refuses a
  service.
- A kind of `position` may fix `held_by: service`.
- The rules of type `agent-operated` name `agent` and `mixed` only
  (`agent_decides_only_reversible`, `agent_not_delegated_irreversible`, `agent_not_accountable`,
  `agent_position_escalates`, `agent_escalation_ends_at_human`, `agent_share_bounded`, and the
  default `steward_answers`): none picks a service. Its `value`
  rule `steward_is_human`, like `compliance_officer_is_human` of `regulated` and
  `engagement_lead_is_human` of `professional-services`, refuses a service.
- `holders` reads the assignments document, not `held_by`: a service position counts its
  holders like any other.
- `orgspec change`: a move to or from `service` is a `change_holder` move; `org.position`
  carries it out with `SetHeldBy`.
- `orgspec simulate`: a deciding position held by a service takes the profile `service` (§
  "The decision-queue model"), and so does a position held by a service that does the steps of
  a process (§ "The work model").

## A change between two revisions

`orgspec change <from.yaml> <to.yaml>` derives the moves from one revision of a design to the
next and prints them in an order of steps in which every design between the two passes
`orgspec check` under the design's types: the structural rules and the gated rules of every
type, after the defaults added their links. `--json` prints one object: the moves, the steps,
or the rules that block. The block `org.change` records a change, its moves and whether it was
ordered or blocked.

The moves (`org.change.Operation`):

- `add_part`, `remove_part`: a part only one design has, with its fields. A part is the same
  part when it has the same name; a renamed part is removed and added.
- `rehome_part`: the part's `in` changes. `change_holder`: a position's `held_by` changes, from
  humans to agents, to a service or back. `set_field`: any other field of a part changes, its
  block included.
- `add_link`, `remove_link`: a link is the same link when every field is the same.
- `relink_link`: a removed link and an added link that differ in `to` alone are one move. A
  link whose `from` changes is a removal and an addition.
- `put_on_border`, `take_off_border`.

Applying the moves from `a` to `b` to `a` gives `b`, compared by organization, types, parts,
links and border; the order of entries and the header (`origin`, `summary`) do not count. Two
documents that name two organizations or two lists of types are no change (exit 2). A move keeps
the value it replaces and does not apply to a design that no longer has it.

A step is one move, or the moves that pass only together: an added part with every move that
writes its name (a link to it, a part placed in it, a border entry), and a removed part with
every move that takes its name out, closed over the parts these moves name. Apart they leave a
part nothing names (`unreachable_parts`) or a name that is no part (`unknown_link_parts`).

The search goes depth first: parts are added first and removed last, a link is added before one
is removed, and a design reached twice is searched once. It checks the first and the last
design, then each step. It is bounded: at most 10000 designs are checked
(`orgspec::change::MAX_CHECKS`). Exit 0 prints the steps. Exit 1 prints, for the deepest point
the search reached, every next step with the first rule it breaks (`blocked: <rule> <subject>
<message>; by move <n>: <move>`); after the bound it says so. A design that breaks a rule
itself is named the same way. Moving accountability for a subject from one position to another
has no order: the removal first breaks `subject_without_accountable`, the addition first
`subject_with_two_accountables`.

A design in use often breaks a rule on purpose. `--accept <file>` names the violations the
change carries along:

- The file is what `orgspec check --json` prints for the first design:
  `orgspec check --json from.yaml > accepted.json`. Read are the objects whose `organization`
  is the design's, and of each entry of their `violations` only `rule` and `subject`. A file
  written by hand needs no more:
  `[{"organization": "kiosk", "violations": [{"rule": "subject_without_accountable",
  "subject": "tea"}]}]`. A file that is no such JSON, or names no object of the design's
  organization, exits 2.
- A violation is accepted when an entry names its rule and its subject. Its message does not
  count, so a forum whose interval changes from `52w` to `26w` still breaks the accepted
  `forum_meets_weekly` of that forum.
- The first design may break the accepted violations and no other; an accepted violation it
  does not break is dropped. Every later design, the last included, may break only the accepted
  violations the design before it broke. An accepted violation a step took away does not come
  back: the accepted set only shrinks along the order.
- A step that breaks a rule beyond them blocks and is named as without `--accept`
  (`blocked: <rule> <subject> <message>; by move <n>: <move>`). An order prints, after the
  steps, one line `kept: <rule> <subject> <message>` for each accepted violation the last
  design still breaks, and the summary says how many were accepted and how many are kept.
  `--json` adds `accepted` (the number read, null without `--accept`) and, for an order,
  `kept`.
- Exceptions work beside it: the check of every design takes out what an unexpired exception
  covers on the day of `--today` first, and only the rest is held to the accepted violations.
  A file written on one day lists no violation an exception covered then; when that exception
  expires before the day of the change, its violation is not accepted.

Measured 2026-11-29 on the largest example, `organizations/notes-company.yaml` (30 parts, 33
links), debug build: a reorganization of 21 moves in 12 steps
(`crates/orgspec/tests/fixtures/change/examples/notes-company-reorganized.yaml`) took 14 checks
and 0.016 s; a change of 14 moves with no order ran to the bound, 10000 checks in 4.9 s (about
0.5 ms a check).

## Simulation

The simulator is the one agenticspec builds: a discrete-event simulation over simulated time,
deterministic per seed, with an exhaustive search and a hill-climbing search over the marked
places of the document. What an organization adds:

- **Load**: requests arrive per offering from its relationships.
- **Flow**: a request becomes work items that follow the steps of a process. Each step is done
  by a position that plays the step's role. A step between two positions is a hand-off.
- **Waiting**: a step that needs a decision waits for the decider: for a position's answer
  delay, or for the next meeting of the forum that settles the class. A stuck item escalates
  along its path after the path's time limit.
- **Capacity**: a position has its seats times the share of its holders. A holder works one
  item at a time.
- **Holders**: a human and an agent differ in speed, cost, error rate and hours. An agent's
  output that needs its accountable position's approval waits for that position.
- **Behaviour profile** (`orgspec-profile/1`): the distributions the specification cannot give:
  step durations per role, error and rework shares, answer delays, hours present, prices.
- **Faults**: a holder away, a position vacant, a demand surge, a forum skipped.

What the search may vary: seats, the agent share of a position, who decides a class, a
delegation's limit, a forum's cadence, an escalation's time limit, the unit a position sits in.

Limit: a simulation scores waiting, load, cost and reach. It does not score whether a decision
was right.

### The decision-queue model

`crates/orgspec-sim` runs one decision route: requests of one class arrive at seeded minutes of
each day, wait for the next meeting of the forum that settles the class, if one does, and are
decided by the deciding part. `orgspec simulate` reads from that part:

- `seats`: each seat decides one request at a time, and the seats decide in parallel. Without
  `seats`, one seat; 1 to 100.
- `held_by`: the behaviour profile of the holder kind. Without `held_by`, and for a deciding
  unit, `human`. A holder kind without a profile is refused by name.

The default profiles are one constant each,
`orgspec_sim::Profile::{HUMAN, AGENT, MIXED, SERVICE}`.
They are stated defaults, not measurements:

| `held_by` | handling time               | wrong decisions | hours          |
| --------- | --------------------------- | --------------- | -------------- |
| `human`   | 100 % of `handling_minutes` | 50 in 1000      | 8 from 09:00   |
| `agent`   | 25 %                        | 100 in 1000     | 24             |
| `mixed`   | 50 %                        | 20 in 1000      | 12 from 07:00  |
| `service` | 10 %                        | 10 in 1000      | 24             |

- Handling time is rounded up to whole minutes. A seat starts work only inside its hours; work
  stops when they end and resumes when they begin again.
- A wrong decision is found when it is taken. The request goes back into the queue at that
  minute (on a forum route it waits for the next meeting), is decided again, and counts under
  `reworked`. Its latency runs from its first arrival. Wrong decisions fall at fixed places,
  not by a draw: of every 1000 decisions of a run, the profile's share. So the arrivals and
  the readings depend on the load and the seed only, and two designs that differ in staffing
  see the same requests.
- Not read yet: `agent_share` (a `mixed` position takes the mixed profile on every seat), the
  `mode` of the decision (every seat decides alone), a profile document that overrides the
  defaults, and the `vary` of `held_by` and `seats` (the model takes their `value`).
- The example pages read the decider as the command does. Their route data
  (`website/src/generated/decision-routes.json`, written by `task docs:generate`) carries
  `heldBy` and `seats` of the decider of each route, read by the same function as the command
  (`orgspec::routes::holder`); a holder kind without a profile fails the generation by name.
  The wasm exports `begin_decisions` and `measure_variant` take the holder kind and the seats
  after the meeting interval; they call `orgspec_sim::page`, which runs natively too. So a
  page and `orgspec simulate` give the same readings for one design, route, load and seed;
  a test of the checker compares them exactly on every decision class of the example designs.

### The work model

The decision-queue model reads one route, so a design that adds seats that do work and decide
nothing would read the same as before. Beside it, `orgspec simulate` runs a work load through
the processes of each design (`orgspec_sim::work`), the Load, Flow and Capacity above:

- **Load**: `--items-per-day` work items (default 24, 0 to 100) arrive at each process that has
  steps, at seeded minutes of each day. The arrivals of a process depend on the seed and the
  process's name only, so two designs with a process of one name see the same items. Zero runs
  no work, and the output is the decision table alone, as before the work model.
- **Flow**: an item takes the steps of its process in order. A step goes to a position whose
  `role` is the step's role: of those in the unit that owns the process if there are any, else
  of all, the one with the least work per seat (queued and in hand); the first by name of
  equals. A step at another position than the step before is a hand-off and is counted.
- **Capacity and holders**: a position has its `seats`, and each seat handles one item at a time
  with the profile of the position's `held_by`, the table above: a `do`, `decide` or `review`
  step takes the profile's share of `--step-minutes` (default 30, 1 to 480, rounded up), inside
  the profile's hours. Of every 1000 handlings at a position, the profile's share is wrong: the
  item goes back into that position's queue and is handled again (`steps_reworked`). A `wait`
  step holds the item for `--step-minutes` and takes no seat.
- **Escalation**: a position's first `escalates` link with an `after` (at least one minute,
  rounded up to whole minutes) is its time limit. An item that has waited that long in the
  position's queue without being started moves to the end of the queue of the position the link
  ends at, which handles the step; it may escalate again from there. When the link ends at a
  part that is no position (a unit, a relationship), the item is counted as escalated and stays.
- **Ownership**: the unit that owns a process is the unit its `accountable` position sits in.
- A process without steps receives no items. A step whose role no position plays keeps its
  items: they count under `backlog` of the design, the unit and the role.
- `--days` and `--seed` are the decision load's; days end as there, and a step that finishes at
  the end of the horizon counts.

Readings, in a second table after an empty line, and under `work` of each design in `--json`
(the load under `work_load`):

| Reading                    | Design and unit                     | Role                                      |
| -------------------------- | ----------------------------------- | ----------------------------------------- |
| `arrived`                  | items that arrived                  | times an item came to one of its steps    |
| `completed`                | items through their last step       | steps finished                            |
| `throughput_per_day`       | completed per day                   | completed per day                         |
| `backlog`                  | arrived and not completed           | items at one of its steps at the end      |
| `lead_time_median_minutes` | arrival to completion, median       | coming to the step to leaving it, median  |
| `lead_time_p90_minutes`    | the same, 90th percentile (rank)    | the same, 90th percentile (rank)          |
| `escalation_rate`          | share of arrived that escalated     | share of its steps that escalated         |

The design adds `processes`, `reworked` (`steps_reworked` in the table), `handoffs` and
`escalations` (steps that escalated, each once). The median of an even count is the mean of the
two middle values. Not read yet: the time a decision step waits for a forum or a decider's
answer delay, `agent_share`, a review that sends an item back to an earlier step, and the seats
a position spends on decisions (the two models do not share seat time).

## Rendering a design

`orgspec render <design.yaml>... --out <dir>` draws any design into a static site, wherever the
design and its types are kept: the type path is the checker's (`--type-path`,
`ORGSPEC_TYPE_PATH`, `./types`, `types` beside the design's directory). It writes:

- `index.html`: one row per design with its types, counts and the verdict of the check.
- `design-<n>-<file>.html` per design: the design as a graph of its parts and links, the
  findings of `orgspec check` on the day `--today` (default: today in UTC), and the KPI
  catalogue of its types (every KPI of each type, the extended types first, with the positions
  its `owner` picks).
- With `--simulate`, `simulate.html`: the decision table and the work table of
  `orgspec simulate` under its default load, one column per design.
- With `--transition <change.json>` (what `orgspec change --json` printed),
  `step-0.html` to `step-<n>.html`: the first design, then the design after each step of the
  change. The moves of the step are highlighted in the graph and in the list of moves; a part or
  link the step took away is drawn faint. A slider and links lead from step to step. The moves
  are applied to the first design given; a move that does not fit it ends the command with
  exit 2.
- `--assignments` is read as `orgspec check` reads it, for the design of its organization. The
  site shows how many holders a position has, never a holder.

The graph has a fixed layout, so one design gives one picture:

| Column | Parts | Order |
| --- | --- | --- |
| 1 | organization, unit | the unit tree: each organization, the units `in` it depth first, indented, by name |
| 2 | position | beside the unit it is `in`, by name; each unit with positions on a band of its rows |
| 3 | role | by name |
| 4 | decision class, forum, process, policy | by block, then by name |
| 5 | offering, relationship, channel, agreement | by block, then by name |
| 6 | every other part | by block, then by name |

An empty column is left out. A link is a curve with an arrow head at `to`; `reports_to` is dark,
`decides` and `delegates` violet, a link a default added dashed. A field that names another part
(a position's `role`, a forum's `convenes`, a budget's `for`, the role of a process step) is a
dotted line. A position is filled by its `held_by`: humans blue, agents violet, mixed amber, a
service teal. A part or link that a violation names has a red outline and a badge with the
count; one whose violation an exception valid on the day takes out of the gate has a dashed
amber outline. A violation of the organization or of a name that is no part is listed only.

The site holds only what its inputs hold, and no path: a file is named by its file name, and a
path given on the command line is taken out of every message of the checker as well (a type file
by its path in its type directory). Before it writes, the command removes from `--out` the pages
an earlier render left (`index.html`, `simulate.html`, `design-*.html`, `step-*.html`) that this
site does not have; every other file in `--out` stays. Every
page carries its style inline and the graph as inline SVG; the step pages carry the slider's
script inline. Each page's content security policy forbids every fetch (`default-src 'none'`),
and a text with `://` is written with the colon as `&#58;`, so no file names a URL. The command
writes the files into `--out` and publishes nothing. The same inputs on the same day give the
same bytes.

## KPIs per block

Every block has KPIs of three kinds, as in agenticspec:

- **Correctness**: a count that must be 0. The structural rules above, and rules of a run:
  decisions taken without the right, spend above a delegation's limit, work accepted by a
  position that plays no role of the step.
- **Completeness**: a share that should be 1: positions filled, subjects with an accountable
  position, key results with a current value, obligations with a control.
- **Quality**: a number with a direction: lead time, decision latency, the share of time work
  waits at a hand-off, span of control, depth of the reporting tree, subjects whose only
  competent holder is one party, commitments broken, cost per fulfilled request.

A posture changes directions and weights: an organization that explores accepts idle capacity
that an organization that operates does not.

The catalogue is `kpis/catalogue.yaml`, format `orgspec-kpis/1`. `scripts/check-kpis.sh` holds
it against the blocks and the events they declare.

## Repository layout

```text
blocks/                 the ESS system `org`: one directory per layer, one file per block
blocks/scenarios/       hand-written scenarios, run on the ESS interpreter
types/                  public organization types (orgspec-type/1)
organizations/          example designs (orgspec-organization/1), all invented
organizations/broken/   one design per rule, valid except for that rule
kpis/                   the KPI catalogue
design/                 this document, organization-types.md
scripts/                check-layers.sh, check-kpis.sh, check-public.sh, check-broken.sh,
                        check-blocks-conform.sh, blocks-digest.sh, their fixtures and tests
crates/orgspec/         the checker: `orgspec check`, `orgspec change`, `orgspec type check`,
                        `orgspec simulate`
crates/orgspec-sim/     the decision-queue model of `orgspec simulate` and the example pages,
                        and the work model of `orgspec simulate`
```

Nothing in this repository describes a real organization. A real organization's type, design
and records live in a repository of its own; see `design/organization-types.md` § "What stays
private".

## What ESS lacks here

Measured with `ess 0.99.2`. Each place carries a comment that starts `# UNMAPPED:` in the block
file, with the code ESS printed and what was taken instead.

- No arithmetic in a guard: spend is sent as a running total, and a delegation's limit is
  compared against an amount the command carries, and a KPI objective stores the floor of
  its baseline instead of a tolerance. An allocation of capacity carries the running total of
  its capacity's active allocations, and that the total is their sum is a KPI
  (`capacity_over_allocated`); the hours a change's moves need are not held against the hours
  allocated to their initiative.
- No guard over a chain of rows: a reporting cycle, a cycle of parent units or parent
  organizations, the chain of `answers_to` and the cover of a unit's sub-units are checked by
  `orgspec check`, not by a block's command; whether every design between the steps of a change
  passes the rules is checked by `orgspec change`, and `org.change` records the outcome.
- A guard reads no variant of a union and compares no two union values (`ESS-COMMAND-002`,
  `ESS-COMMAND-003`). So the decider of a decision right is a struct with two optional fields,
  a channel's participant and the grantee of a grant are two fields, a forum holds its own parts
  and the parties outside it in two lists (so that a forum of no own part is refused), the same
  part named twice in a forum's `convenes` is not refused, accountability is keyed by its
  subject, and a unit that makes an agreement with itself is not refused.
- A guard compares no field of the subject with a field of a related row (`ESS-COMMAND-003`).
  So a unit under a parent of another organization, a position whose role and unit belong to
  two organizations, a change between revisions of two designs, and two `decides` links marked
  `any_of` of one class and scope in two modes are not refused.
- An entity keyed by the identifier of another entity is read through that identifier by no
  command (`ESS-COMMAND-004`): a sign-off of a decision has an identity of its own, and that a
  decision has at most one sign-off is not held.
- A command reads one kind of related row: a guard over a set of rows
  (`when_related: {entity, where}`) beside a guard on the subject is `ESS-COMMAND-009`. So a
  role renamed to a name another role of its organization has, and an accepted invitation whose
  party already holds an open membership of the organization, are not refused; the KPIs
  `role_name_taken_twice` and `membership_open_twice` count them. Inviting a registered party
  addresses no subject and refuses a second open membership (`MembershipAlreadyOpen`).
- A guard over a set of rows of the entity a command creates can cost every route through it.
  A role refused for a name another role of its organization has validates, and synthesis then
  reaches no drafted role (`ESS-SYNTH-004`): about 100 scenarios of role, position, capacity,
  competence, process and work. Not refused; `role_name_taken_twice` counts it. The same guard
  on a membership (one party, one organization) costs nothing.
- Synthesis cannot arrange a stored optional field that is absent (`ESS-SYNTH-003`), so a
  branch that needs one is not reached. Joining an invitation to an address is not refused
  (`member_without_party` counts it), and a refusal that needs an absent field gets a
  hand-written scenario. Synthesis routes a row through the first command by name that moves
  it; `org.membership` names its acceptance `RedeemInvitation` so that routes join through
  `JoinOrganization` (`ESS-CF-OUTCOME` on the suspend, resume and end scenarios under the name
  `AcceptInvitation`).
- A view filters on no union and on no optional parameter (`ESS-VIEW-002`, `ESS-SYNTH-005`), and
  a filter on an optional field is not answered while a row leaves it absent (`ESS-CF-TARGET`):
  the views publish such a field and the reader filters.
- No element of a list at a stored index, no time plus duration, no order on durations
  (`ESS-SPEC-012`, `ESS-COMMAND-002`): the wait of an escalation level, the cadence of a forum and
  the review interval of a grant are stored and not held, and neither are the length of a turn
  of a rotation and which member of its pool is next. The channel of an escalation level is
  stored as given: a guard reads no element of the list of levels. A decision class's default
  wait is stored and not held: the consumer computes a decision's due instant from it.
- Some rules validate and get no synthesized scenario (`ESS-SYNTH-001`, `-003`, `-004`, `-008`):
  a self-reference, a state reached only through a guarded step of another row, a command that
  addresses a subject and guards on a row it names. Each needs a hand-written scenario under
  `blocks/scenarios/`.
- Synthesis writes 32 scenarios that the interpreter refuses (`ESS-CF-OUTCOME`). A command that
  reads a related row through a stored field is arranged with the compared inputs left at their
  defaults: the chosen option is no member of the stored options, the instant is before the due
  instant, the position is not the one the work item is at. The three guards stay.
  `blocks/known-failing.txt` names the 32 scenarios under their cause, hand-written
  scenarios under `blocks/scenarios/` reach the same outcomes, and
  `scripts/check-blocks-conform.sh` fails on a failure that is not listed and on a listed
  scenario that passes. Not held yet: a floor for the number of scenarios.
- No import: a consumer and an organization type's extension copy the blocks and prove the
  copy by digest.

## Build order

1. Blocks: 34 domains in 13 layers, validated, layer-checked, with hand-written scenarios.
2. Types and the checker: `orgspec-type/1`, `orgspec check`, the public types, the examples.
3. KPI catalogue.
4. Lowering a design to commands of `org.design`, run on the ESS interpreter.
5. Simulator and search, on the crates agenticspec builds; behaviour profile; experiments.
6. Docs site: every block by layer with its KPIs, every type, every example.
7. Planned blocks.
8. Lifting an observed organization into a design and a run.
