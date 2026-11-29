//! Bounded, minute-resolution simulation of work items through the processes of one
//! organization.
//!
//! Items of each process arrive at seeded minutes of each day; the arrivals of a process depend
//! on the seed and its name only. An item takes the steps of its process in order. A step is
//! handed to a position that plays the step's role, one in the unit that owns the process when
//! that unit has such a position, else any; of those the one with the least work per seat, the
//! first of equals. A seat of that
//! position handles the item inside its holder's hours, at its holder's share of the step
//! minutes; of every thousand handlings at a position its holder's error share is wrong and the
//! item is handled again at that position. A `wait` step holds the item for the step minutes
//! and takes no seat. An item that has waited at a position for that position's escalation time
//! moves to the position it escalates to; when the escalation ends at a part that has no seats,
//! the item is counted as escalated and stays. Consecutive steps at two positions are a
//! hand-off. Completions exactly at the end of the horizon count.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap, VecDeque};

use serde::Serialize;

use crate::{InputError, MINUTES_PER_DAY, Profile, Rng};

/// The work every organization of one comparison runs under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct WorkLoad {
    /// Items that arrive each day at each process.
    pub items_per_day: u32,
    /// Minutes a step takes a holder at 100 % of the handling time, and a `wait` step lasts.
    pub step_minutes: u32,
    pub days: u32,
    pub seed: u32,
}

/// What a step of a process is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    Do,
    Decide,
    Review,
    Wait,
}

impl Activity {
    pub const ALL: [Activity; 4] = [
        Activity::Do,
        Activity::Decide,
        Activity::Review,
        Activity::Wait,
    ];

    pub fn parse(name: &str) -> Option<Activity> {
        Activity::ALL.into_iter().find(|kind| kind.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            Activity::Do => "do",
            Activity::Decide => "decide",
            Activity::Review => "review",
            Activity::Wait => "wait",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub role: String,
    pub activity: Activity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Process {
    pub name: String,
    /// The unit that owns the process.
    pub unit: Option<String>,
    pub steps: Vec<Step>,
}

/// Where an item that waits too long at a position goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Escalation {
    /// Index of the position it escalates to; none for a part without seats.
    pub to: Option<usize>,
    /// Minutes an item waits at the position before it escalates; at least one.
    pub after_minutes: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    pub name: String,
    pub role: String,
    pub unit: Option<String>,
    pub seats: u32,
    pub profile: Profile,
    pub escalation: Option<Escalation>,
}

/// The positions and processes of one organization, as the work model reads them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Organization {
    pub positions: Vec<Position>,
    pub processes: Vec<Process>,
}

/// The flow through one scope: the organization, a unit or a role.
#[derive(Debug, PartialEq, Serialize)]
pub struct Flow {
    /// Items that arrived; for a role, the times an item came to one of its steps.
    pub arrived: u32,
    pub completed: u32,
    pub throughput_per_day: f64,
    /// Arrived and not completed at the end of the run.
    pub backlog: u32,
    /// Arrival to completion; for a role, coming to the step to leaving it.
    pub lead_time_median_minutes: Option<f64>,
    pub lead_time_p90_minutes: Option<u32>,
    /// Of the arrived, the share that escalated at least once.
    pub escalation_rate: Option<f64>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Scoped {
    pub name: String,
    #[serde(flatten)]
    pub flow: Flow,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct WorkReading {
    /// Processes with at least one step.
    pub processes: u32,
    #[serde(flatten)]
    pub flow: Flow,
    /// Handlings that were wrong and done again.
    pub reworked: u32,
    /// Moves of an item to a position other than the one that did its previous step.
    pub handoffs: u32,
    /// Steps of items that escalated: the item moved along an escalation, or waited out the time
    /// limit of an escalation that ends at a part without seats. A step counts once.
    pub escalations: u32,
    /// One entry per unit that owns a process, by name.
    pub units: Vec<Scoped>,
    /// One entry per role of a step, by name.
    pub roles: Vec<Scoped>,
}

/// FNV-1a over the bytes of a name: the key of a process's arrivals.
fn key(name: &str) -> u64 {
    name.bytes().fold(0xCBF2_9CE4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
    })
}

/// The arrival minutes of the items of the process `name` under `load`, in order. They depend on
/// the seed, the items per day and the name only, so every organization that has a process of
/// that name sees the same items.
pub fn arrivals(name: &str, load: WorkLoad) -> Vec<u32> {
    let mut rng = Rng(key(name) ^ u64::from(load.seed) ^ Rng::STEP);
    rng.draw();
    let mut minutes = Vec::with_capacity((load.items_per_day * load.days) as usize);
    for day in 0..load.days {
        let start = minutes.len();
        for _ in 0..load.items_per_day {
            let minute = (rng.draw() % u64::from(MINUTES_PER_DAY)) as u32;
            minutes.push(day * MINUTES_PER_DAY + minute);
        }
        minutes[start..].sort_unstable();
    }
    minutes
}

fn bounded(field: &'static str, value: u32, min: u32, max: u32) -> Result<(), InputError> {
    if (min..=max).contains(&value) {
        Ok(())
    } else {
        Err(InputError {
            field,
            value,
            min,
            max,
        })
    }
}

fn validate(organization: &Organization, load: WorkLoad) -> Result<(), InputError> {
    bounded("items_per_day", load.items_per_day, 0, 100)?;
    bounded("step_minutes", load.step_minutes, 1, 480)?;
    bounded("days", load.days, 1, 90)?;
    bounded("seed", load.seed, 0, 1_000_000)?;
    let last = organization.positions.len().saturating_sub(1) as u32;
    for position in &organization.positions {
        let profile = position.profile;
        bounded("seats", position.seats, 1, 100)?;
        bounded("handling_percent", profile.handling_percent, 1, 1000)?;
        bounded("errors_per_mille", profile.errors_per_mille, 0, 500)?;
        bounded("hours_per_day", profile.hours_per_day, 1, 24)?;
        bounded("from_minute", profile.from_minute, 0, MINUTES_PER_DAY - 1)?;
        if let Some(escalation) = position.escalation {
            bounded("after_minutes", escalation.after_minutes, 1, 525_600)?;
            if let Some(to) = escalation.to {
                bounded("to", u32::try_from(to).unwrap_or(u32::MAX), 0, last)?;
            }
        }
    }
    Ok(())
}

struct Item {
    process: usize,
    arrival: u32,
    step: usize,
    /// The minute it came to its current step.
    entered: u32,
    /// The minute it entered the queue of its current position.
    queued: u32,
    /// The position that holds it at its current step; none at a step no position plays.
    desk: Option<usize>,
    /// The position that did its previous step.
    previous: Option<usize>,
    step_escalated: bool,
    escalated: bool,
    done: bool,
}

#[derive(Clone, Copy, Default)]
struct Seat {
    free_at: u32,
    /// The item it handles and the minute it is done.
    busy: Option<(usize, u32)>,
}

struct Desk {
    seats: Vec<Seat>,
    /// Item indices, ordered by the minute they were queued, then by index.
    queue: VecDeque<usize>,
    /// Thousandths of a wrong handling owed.
    debt: u32,
    /// Minutes one handling takes here.
    minutes: u32,
}

#[derive(Default)]
struct Tally {
    arrived: u32,
    completed: u32,
    times: Vec<u32>,
    escalated: u32,
    backlog: u32,
}

impl Tally {
    fn flow(&mut self, days: u32) -> Flow {
        self.times.sort_unstable();
        let n = self.times.len();
        Flow {
            arrived: self.arrived,
            completed: self.completed,
            throughput_per_day: f64::from(self.completed) / f64::from(days),
            backlog: self.backlog,
            lead_time_median_minutes: (n > 0)
                .then(|| (f64::from(self.times[(n - 1) / 2]) + f64::from(self.times[n / 2])) / 2.0),
            lead_time_p90_minutes: (n > 0).then(|| self.times[(9 * n).div_ceil(10) - 1]),
            escalation_rate: (self.arrived > 0)
                .then(|| f64::from(self.escalated) / f64::from(self.arrived)),
        }
    }

    fn add(&mut self, other: &Tally) {
        self.arrived += other.arrived;
        self.completed += other.completed;
        self.times.extend_from_slice(&other.times);
        self.escalated += other.escalated;
        self.backlog += other.backlog;
    }
}

/// One event of the run. At one minute, finishes go first, then the ends of waits, arrivals,
/// starts and escalations; so an item that starts at the minute its time limit runs out does
/// not escalate.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Event {
    Finish { desk: usize, seat: usize },
    WaitEnd { item: usize },
    Arrival { index: usize },
    Start { desk: usize, seat: usize },
    Escalate { desk: usize },
}

impl Event {
    fn rank(self) -> u8 {
        match self {
            Event::Finish { .. } => 0,
            Event::WaitEnd { .. } => 1,
            Event::Arrival { .. } => 2,
            Event::Start { .. } => 3,
            Event::Escalate { .. } => 4,
        }
    }
}

struct Run<'a> {
    organization: &'a Organization,
    load: WorkLoad,
    /// For each process and step, the positions it may be handed to.
    candidates: Vec<Vec<Vec<usize>>>,
    /// For each process and step, the index of its role in `roles`.
    step_roles: Vec<Vec<usize>>,
    desks: Vec<Desk>,
    items: Vec<Item>,
    waits: BinaryHeap<Reverse<(u32, usize)>>,
    processes: Vec<Tally>,
    roles: Vec<Tally>,
    reworked: u32,
    handoffs: u32,
    escalations: u32,
}

impl Run<'_> {
    fn activity(&self, item: usize) -> Activity {
        let item = &self.items[item];
        self.organization.processes[item.process].steps[item.step].activity
    }

    fn role(&self, item: usize) -> usize {
        let item = &self.items[item];
        self.step_roles[item.process][item.step]
    }

    /// The candidate with the least work per seat; the first of equals.
    fn choose(&self, item: usize) -> Option<usize> {
        let item = &self.items[item];
        let mut best: Option<(usize, u64, u64)> = None;
        for &desk in &self.candidates[item.process][item.step] {
            let state = &self.desks[desk];
            let busy = state
                .seats
                .iter()
                .filter(|seat| seat.busy.is_some())
                .count();
            let work = (state.queue.len() + busy) as u64;
            let seats = state.seats.len() as u64;
            if best.is_none_or(|(_, best_work, best_seats)| work * best_seats < best_work * seats) {
                best = Some((desk, work, seats));
            }
        }
        best.map(|(desk, _, _)| desk)
    }

    fn enqueue(&mut self, item: usize, desk: usize, minute: u32) {
        self.items[item].queued = minute;
        self.items[item].desk = Some(desk);
        let items = &self.items;
        let queue = &mut self.desks[desk].queue;
        let at = queue.partition_point(|&other| (items[other].queued, other) < (minute, item));
        queue.insert(at, item);
    }

    fn mark_escalated(&mut self, item: usize) {
        if self.items[item].step_escalated {
            return;
        }
        let role = self.role(item);
        let state = &mut self.items[item];
        state.step_escalated = true;
        self.escalations += 1;
        self.roles[role].escalated += 1;
        if !state.escalated {
            state.escalated = true;
            self.processes[state.process].escalated += 1;
        }
    }

    /// Counts an escalation that ends at a part without seats when the item has waited out its
    /// time limit at `desk` by `minute`.
    fn waited_out(&mut self, item: usize, desk: usize, minute: u32) {
        if let Some(Escalation {
            to: None,
            after_minutes,
        }) = self.organization.positions[desk].escalation
            && minute - self.items[item].queued >= after_minutes
        {
            self.mark_escalated(item);
        }
    }

    fn enter(&mut self, item: usize, step: usize, minute: u32) {
        let state = &mut self.items[item];
        state.step = step;
        state.entered = minute;
        state.step_escalated = false;
        state.desk = None;
        let role = self.role(item);
        self.roles[role].arrived += 1;
        let Some(desk) = self.choose(item) else {
            return;
        };
        if self.items[item]
            .previous
            .is_some_and(|previous| previous != desk)
        {
            self.handoffs += 1;
        }
        if self.activity(item) == Activity::Wait {
            self.items[item].desk = Some(desk);
            self.waits
                .push(Reverse((minute + self.load.step_minutes, item)));
        } else {
            self.enqueue(item, desk, minute);
        }
    }

    fn advance(&mut self, item: usize, minute: u32) {
        let role = self.role(item);
        let state = &mut self.items[item];
        self.roles[role].completed += 1;
        self.roles[role].times.push(minute - state.entered);
        state.previous = state.desk;
        let next = state.step + 1;
        if next < self.organization.processes[state.process].steps.len() {
            self.enter(item, next, minute);
        } else {
            state.done = true;
            let process = &mut self.processes[state.process];
            process.completed += 1;
            process.times.push(minute - state.arrival);
        }
    }

    /// The next event and its minute.
    fn next(&self, arrivals: &[(u32, usize)], next_arrival: usize) -> Option<(u32, Event)> {
        let mut events = Vec::new();
        for (index, desk) in self.desks.iter().enumerate() {
            let profile = self.organization.positions[index].profile;
            let mut free: Option<(u32, usize)> = None;
            for (seat_index, seat) in desk.seats.iter().enumerate() {
                match seat.busy {
                    Some((_, finish)) => events.push((
                        finish,
                        Event::Finish {
                            desk: index,
                            seat: seat_index,
                        },
                    )),
                    None => {
                        if free.is_none_or(|(at, _)| seat.free_at < at) {
                            free = Some((seat.free_at, seat_index));
                        }
                    }
                }
            }
            let Some(&front) = desk.queue.front() else {
                continue;
            };
            let queued = self.items[front].queued;
            if let Some((free_at, seat)) = free {
                events.push((
                    profile.next_work_minute(free_at.max(queued)),
                    Event::Start { desk: index, seat },
                ));
            }
            if let Some(Escalation {
                to: Some(_),
                after_minutes,
            }) = self.organization.positions[index].escalation
            {
                events.push((queued + after_minutes, Event::Escalate { desk: index }));
            }
        }
        if let Some(Reverse((end, item))) = self.waits.peek() {
            events.push((*end, Event::WaitEnd { item: *item }));
        }
        if let Some((minute, _)) = arrivals.get(next_arrival) {
            events.push((
                *minute,
                Event::Arrival {
                    index: next_arrival,
                },
            ));
        }
        events
            .into_iter()
            .min_by_key(|(minute, event)| (*minute, event.rank(), *event))
    }
}

/// Runs `load` through the processes of `organization`.
pub fn run(organization: &Organization, load: WorkLoad) -> Result<WorkReading, InputError> {
    validate(organization, load)?;
    let mut role_names: BTreeMap<&str, usize> = BTreeMap::new();
    for process in &organization.processes {
        for step in &process.steps {
            role_names.insert(&step.role, 0);
        }
    }
    for (index, value) in role_names.values_mut().enumerate() {
        *value = index;
    }
    let candidates = organization
        .processes
        .iter()
        .map(|process| {
            process
                .steps
                .iter()
                .map(|step| {
                    let playing: Vec<usize> = (0..organization.positions.len())
                        .filter(|index| organization.positions[*index].role == step.role)
                        .collect();
                    let owning: Vec<usize> = playing
                        .iter()
                        .copied()
                        .filter(|index| {
                            process.unit.is_some()
                                && organization.positions[*index].unit == process.unit
                        })
                        .collect();
                    if owning.is_empty() { playing } else { owning }
                })
                .collect()
        })
        .collect();
    let step_roles = organization
        .processes
        .iter()
        .map(|process| {
            process
                .steps
                .iter()
                .map(|step| role_names[step.role.as_str()])
                .collect()
        })
        .collect();
    let desks = organization
        .positions
        .iter()
        .map(|position| Desk {
            seats: vec![Seat::default(); position.seats as usize],
            queue: VecDeque::new(),
            debt: 0,
            minutes: (load.step_minutes * position.profile.handling_percent).div_ceil(100),
        })
        .collect();
    let mut all_arrivals: Vec<(u32, usize)> = Vec::new();
    for (index, process) in organization.processes.iter().enumerate() {
        if !process.steps.is_empty() {
            all_arrivals.extend(
                arrivals(&process.name, load)
                    .into_iter()
                    .map(|minute| (minute, index)),
            );
        }
    }
    all_arrivals.sort_unstable();

    let mut run = Run {
        organization,
        load,
        candidates,
        step_roles,
        desks,
        items: Vec::with_capacity(all_arrivals.len()),
        waits: BinaryHeap::new(),
        processes: organization
            .processes
            .iter()
            .map(|_| Tally::default())
            .collect(),
        roles: role_names.iter().map(|_| Tally::default()).collect(),
        reworked: 0,
        handoffs: 0,
        escalations: 0,
    };
    let horizon = load.days * MINUTES_PER_DAY;
    let mut next_arrival = 0;
    while let Some((minute, event)) = run.next(&all_arrivals, next_arrival) {
        if minute > horizon {
            break;
        }
        match event {
            Event::Finish { desk, seat } => {
                let state = &mut run.desks[desk];
                let (item, finish) = state.seats[seat].busy.take().expect("a busy seat");
                state.seats[seat].free_at = finish;
                state.debt += organization.positions[desk].profile.errors_per_mille;
                if state.debt >= 1000 {
                    state.debt -= 1000;
                    run.reworked += 1;
                    run.enqueue(item, desk, finish);
                } else {
                    run.advance(item, finish);
                }
            }
            Event::WaitEnd { item } => {
                run.waits.pop();
                run.advance(item, minute);
            }
            Event::Arrival { index } => {
                next_arrival += 1;
                let process = all_arrivals[index].1;
                run.processes[process].arrived += 1;
                run.items.push(Item {
                    process,
                    arrival: minute,
                    step: 0,
                    entered: minute,
                    queued: minute,
                    desk: None,
                    previous: None,
                    step_escalated: false,
                    escalated: false,
                    done: false,
                });
                run.enter(run.items.len() - 1, 0, minute);
            }
            Event::Start { desk, seat } => {
                let item = run.desks[desk].queue.pop_front().expect("a queued item");
                run.waited_out(item, desk, minute);
                let profile = organization.positions[desk].profile;
                let state = &mut run.desks[desk];
                state.seats[seat].busy = Some((item, profile.finish(minute, state.minutes)));
            }
            Event::Escalate { desk } => {
                let item = run.desks[desk].queue.pop_front().expect("a queued item");
                run.mark_escalated(item);
                let to = organization.positions[desk]
                    .escalation
                    .and_then(|escalation| escalation.to)
                    .expect("an escalation to a position");
                run.enqueue(item, to, minute);
            }
        }
    }
    for desk in 0..run.desks.len() {
        let queued: Vec<usize> = run.desks[desk].queue.iter().copied().collect();
        for item in queued {
            run.waited_out(item, desk, horizon);
        }
    }
    for item in 0..run.items.len() {
        if !run.items[item].done {
            let role = run.role(item);
            run.roles[role].backlog += 1;
            run.processes[run.items[item].process].backlog += 1;
        }
    }

    let days = load.days;
    let mut total = Tally::default();
    let mut units: BTreeMap<&str, Tally> = BTreeMap::new();
    for (process, tally) in organization.processes.iter().zip(&run.processes) {
        total.add(tally);
        if let Some(unit) = &process.unit {
            units.entry(unit).or_default().add(tally);
        }
    }
    let roles = role_names
        .keys()
        .zip(run.roles.iter_mut())
        .map(|(name, tally)| Scoped {
            name: (*name).to_string(),
            flow: tally.flow(days),
        })
        .collect();
    Ok(WorkReading {
        processes: organization
            .processes
            .iter()
            .filter(|process| !process.steps.is_empty())
            .count() as u32,
        flow: total.flow(days),
        reworked: run.reworked,
        handoffs: run.handoffs,
        escalations: run.escalations,
        units: units
            .into_iter()
            .map(|(name, mut tally)| Scoped {
                name: name.to_string(),
                flow: tally.flow(days),
            })
            .collect(),
        roles,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRESENT: Profile = Profile::ALWAYS_PRESENT;

    fn load(items_per_day: u32, step_minutes: u32, days: u32) -> WorkLoad {
        WorkLoad {
            items_per_day,
            step_minutes,
            days,
            seed: 7,
        }
    }

    fn position(name: &str, role: &str, seats: u32, profile: Profile) -> Position {
        Position {
            name: name.into(),
            role: role.into(),
            unit: Some("line".into()),
            seats,
            profile,
            escalation: None,
        }
    }

    fn process(name: &str, steps: &[(&str, Activity)]) -> Process {
        Process {
            name: name.into(),
            unit: Some("line".into()),
            steps: steps
                .iter()
                .map(|(role, activity)| Step {
                    role: (*role).into(),
                    activity: *activity,
                })
                .collect(),
        }
    }

    fn one_step(seats: u32, profile: Profile) -> Organization {
        Organization {
            positions: vec![position("clerk", "clerk_role", seats, profile)],
            processes: vec![process("claim", &[("clerk_role", Activity::Do)])],
        }
    }

    #[test]
    fn arrivals_depend_on_the_seed_and_the_process_name_only() {
        let base = load(5, 30, 3);
        let claims = arrivals("claim", base);
        assert_eq!(claims.len(), 15);
        assert!(claims.is_sorted());
        for day in 0..3 {
            let in_day = claims
                .iter()
                .filter(|minute| **minute / MINUTES_PER_DAY == day)
                .count();
            assert_eq!(in_day, 5);
        }
        assert_eq!(claims, arrivals("claim", base));
        assert_eq!(
            claims,
            arrivals(
                "claim",
                WorkLoad {
                    step_minutes: 90,
                    ..base
                }
            )
        );
        assert_ne!(claims, arrivals("order", base));
        assert_ne!(claims, arrivals("claim", WorkLoad { seed: 8, ..base }));
        let mut longer = arrivals("claim", WorkLoad { days: 4, ..base });
        longer.truncate(15);
        assert_eq!(claims, longer);
    }

    #[test]
    fn each_item_takes_the_step_minutes_on_a_free_seat() {
        let reading = run(&one_step(5, PRESENT), load(4, 30, 2)).unwrap();
        assert_eq!(reading.processes, 1);
        let flow = &reading.flow;
        assert_eq!((flow.arrived, flow.completed, flow.backlog), (8, 8, 0));
        assert_eq!(flow.throughput_per_day, 4.0);
        assert_eq!(flow.lead_time_median_minutes, Some(30.0));
        assert_eq!(flow.lead_time_p90_minutes, Some(30));
        assert_eq!(flow.escalation_rate, Some(0.0));
        assert_eq!(
            (reading.reworked, reading.handoffs, reading.escalations),
            (0, 0, 0)
        );
        assert_eq!(reading.units.len(), 1);
        assert_eq!(reading.units[0].name, "line");
        assert_eq!(reading.units[0].flow, reading.flow);
        assert_eq!(reading.roles.len(), 1);
        assert_eq!(reading.roles[0].name, "clerk_role");
        assert_eq!(reading.roles[0].flow, reading.flow);
    }

    #[test]
    fn more_seats_and_faster_holders_shorten_the_lead_time() {
        let work = load(40, 60, 3);
        let one = run(&one_step(1, PRESENT), work).unwrap();
        let ten = run(&one_step(10, PRESENT), work).unwrap();
        assert_eq!(one.flow.arrived, ten.flow.arrived);
        assert!(ten.flow.completed > one.flow.completed);
        assert!(ten.flow.backlog < one.flow.backlog);
        assert!(ten.flow.lead_time_median_minutes < one.flow.lead_time_median_minutes);
        let agent = run(&one_step(1, Profile::AGENT), work).unwrap();
        assert!(agent.flow.completed > one.flow.completed);
        assert!(agent.reworked > 0);
    }

    #[test]
    fn a_seat_works_only_in_its_hours() {
        let human = Profile {
            errors_per_mille: 0,
            ..Profile::HUMAN
        };
        let reading = run(&one_step(10, human), load(20, 30, 1)).unwrap();
        // Items that arrive after 16:30 are not done by midnight.
        let late = arrivals("claim", load(20, 30, 1))
            .into_iter()
            .filter(|minute| *minute > 16 * 60 + 30)
            .count() as u32;
        assert!(late > 0);
        assert_eq!(reading.flow.backlog, late);
    }

    #[test]
    fn a_wrong_handling_is_done_again() {
        let sloppy = Profile {
            errors_per_mille: 500,
            ..PRESENT
        };
        // Every second handling is wrong: the second item is done twice.
        let reading = run(&one_step(10, sloppy), load(2, 30, 1)).unwrap();
        assert_eq!(reading.reworked, 1);
        assert_eq!(reading.flow.completed, 2);
        assert_eq!(reading.flow.lead_time_p90_minutes, Some(60));
        assert_eq!(reading.flow.lead_time_median_minutes, Some(45.0));
    }

    #[test]
    fn a_step_at_another_position_is_a_hand_off_and_a_wait_takes_no_seat() {
        let organization = Organization {
            positions: vec![
                position("clerk", "clerk_role", 50, PRESENT),
                position("lead", "lead_role", 50, PRESENT),
            ],
            processes: vec![process(
                "claim",
                &[
                    ("clerk_role", Activity::Do),
                    ("clerk_role", Activity::Review),
                    ("lead_role", Activity::Wait),
                    ("lead_role", Activity::Decide),
                ],
            )],
        };
        let reading = run(&organization, load(3, 20, 1)).unwrap();
        let flow = &reading.flow;
        assert_eq!(flow.completed, 3);
        assert_eq!(reading.handoffs, 3);
        assert_eq!(flow.lead_time_median_minutes, Some(80.0));
        let roles: Vec<(&str, u32, Option<f64>)> = reading
            .roles
            .iter()
            .map(|role| {
                (
                    role.name.as_str(),
                    role.flow.arrived,
                    role.flow.lead_time_median_minutes,
                )
            })
            .collect();
        assert_eq!(
            roles,
            [("clerk_role", 6, Some(20.0)), ("lead_role", 6, Some(20.0))]
        );
    }

    #[test]
    fn the_step_goes_to_a_position_of_the_owning_unit_with_the_least_work_per_seat() {
        let mut far = position("far", "clerk_role", 50, PRESENT);
        far.unit = Some("elsewhere".into());
        let near = position("near", "clerk_role", 1, PRESENT);
        let organization = Organization {
            positions: vec![far, near],
            processes: vec![process("claim", &[("clerk_role", Activity::Do)])],
        };
        let reading = run(&organization, load(40, 120, 1)).unwrap();
        // One seat of the owning unit takes every item, so most still wait at the end.
        assert!(reading.flow.backlog > 20);

        let organization = Organization {
            positions: vec![
                position("a", "clerk_role", 1, PRESENT),
                position("b", "clerk_role", 1, PRESENT),
            ],
            processes: vec![process("claim", &[("clerk_role", Activity::Do)])],
        };
        let shared = run(&organization, load(40, 120, 1)).unwrap();
        let single = run(&one_step(1, PRESENT), load(40, 120, 1)).unwrap();
        assert!(shared.flow.completed > single.flow.completed);
    }

    #[test]
    fn an_item_that_waits_too_long_escalates_along_the_path() {
        let mut clerk = position("clerk", "clerk_role", 1, PRESENT);
        clerk.escalation = Some(Escalation {
            to: Some(1),
            after_minutes: 60,
        });
        let organization = Organization {
            positions: vec![clerk, position("lead", "lead_role", 5, PRESENT)],
            processes: vec![process("claim", &[("clerk_role", Activity::Do)])],
        };
        let reading = run(&organization, load(60, 120, 1)).unwrap();
        assert!(reading.escalations > 0);
        let rate = reading.flow.escalation_rate.unwrap();
        assert!(rate > 0.0 && rate < 1.0);
        assert_eq!(
            reading.flow.escalation_rate,
            Some(f64::from(reading.escalations) / 60.0)
        );
        let without = run(&one_step(1, PRESENT), load(60, 120, 1)).unwrap();
        assert!(reading.flow.completed > without.flow.completed);
        assert_eq!(without.flow.escalation_rate, Some(0.0));

        // To a part without seats: counted, and the item stays.
        let mut clerk = position("clerk", "clerk_role", 1, PRESENT);
        clerk.escalation = Some(Escalation {
            to: None,
            after_minutes: 60,
        });
        let organization = Organization {
            positions: vec![clerk],
            processes: vec![process("claim", &[("clerk_role", Activity::Do)])],
        };
        let stays = run(&organization, load(60, 120, 1)).unwrap();
        assert_eq!(stays.flow.completed, without.flow.completed);
        assert!(stays.escalations > 0);
        assert_eq!(
            stays.flow.escalation_rate,
            Some(f64::from(stays.escalations) / 60.0)
        );
    }

    #[test]
    fn a_step_no_position_plays_keeps_its_items() {
        let organization = Organization {
            positions: vec![position("clerk", "clerk_role", 5, PRESENT)],
            processes: vec![
                process(
                    "claim",
                    &[("nobody", Activity::Do), ("clerk_role", Activity::Do)],
                ),
                Process {
                    name: "empty".into(),
                    unit: None,
                    steps: Vec::new(),
                },
            ],
        };
        let reading = run(&organization, load(4, 30, 1)).unwrap();
        assert_eq!(reading.processes, 1);
        assert_eq!((reading.flow.arrived, reading.flow.completed), (4, 0));
        assert_eq!(reading.flow.backlog, 4);
        assert_eq!(reading.flow.lead_time_median_minutes, None);
        let nobody = reading
            .roles
            .iter()
            .find(|role| role.name == "nobody")
            .unwrap();
        assert_eq!((nobody.flow.arrived, nobody.flow.backlog), (4, 4));
    }

    #[test]
    fn the_same_organization_and_load_give_the_same_reading() {
        let work = load(30, 45, 5);
        let organization = one_step(2, Profile::HUMAN);
        assert_eq!(
            run(&organization, work).unwrap(),
            run(&organization, work).unwrap()
        );
        assert_ne!(
            run(&organization, work).unwrap(),
            run(&organization, WorkLoad { seed: 8, ..work }).unwrap()
        );
    }

    #[test]
    fn reports_an_invalid_load_or_position() {
        let organization = one_step(1, PRESENT);
        for (work, field) in [
            (load(101, 30, 1), "items_per_day"),
            (load(1, 0, 1), "step_minutes"),
            (load(1, 481, 1), "step_minutes"),
            (load(1, 30, 0), "days"),
            (load(1, 30, 91), "days"),
            (
                WorkLoad {
                    seed: 1_000_001,
                    ..load(1, 30, 1)
                },
                "seed",
            ),
        ] {
            assert_eq!(run(&organization, work).unwrap_err().field, field);
        }
        assert_eq!(
            run(&one_step(0, PRESENT), load(1, 30, 1))
                .unwrap_err()
                .field,
            "seats"
        );
        let mut late = one_step(1, PRESENT);
        late.positions[0].escalation = Some(Escalation {
            to: None,
            after_minutes: 0,
        });
        assert_eq!(
            run(&late, load(1, 30, 1)).unwrap_err().field,
            "after_minutes"
        );
    }
}
