//! Bounded, minute-resolution simulation of one declared decision route.
//!
//! Arrivals fall inside each day and enter one FIFO queue. An arrival at a
//! meeting time waits for the following meeting. Once eligible, a request
//! starts on the seat of the decider that is free first, inside that seat's
//! working hours; work stops when the hours end and resumes when they begin
//! again. Seats serve in parallel. Of every thousand decisions, the holder
//! profile's error share is wrong: such a decision goes back into the queue
//! when it is taken and is handled again. Completions exactly at a day's end
//! belong to that day, including the end of the simulation horizon.

use std::{collections::VecDeque, fmt};

use serde::Serialize;

pub mod work;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

const MINUTES_PER_DAY: u32 = 24 * 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inputs {
    pub requests_per_day: u32,
    pub handling_minutes: u32,
    pub days: u32,
    pub seed: u32,
    /// Zero admits a request on arrival. A positive value gives the meeting cadence in minutes.
    pub forum_minutes: u32,
}

/// How the holders of one kind decide. The values of the constants are stated defaults, not
/// measurements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Profile {
    /// Minutes one decision takes, as a percentage of the load's handling minutes, rounded up.
    pub handling_percent: u32,
    /// Decisions in a thousand that are wrong and handled again.
    pub errors_per_mille: u32,
    /// Hours a seat works each day.
    pub hours_per_day: u32,
    /// The minute of the day the working hours begin; they may run past midnight.
    pub from_minute: u32,
}

impl Profile {
    /// A person: the load's handling time, one decision in twenty wrong, 09:00 to 17:00.
    pub const HUMAN: Profile = Profile {
        handling_percent: 100,
        errors_per_mille: 50,
        hours_per_day: 8,
        from_minute: 9 * 60,
    };
    /// An agent: a quarter of the handling time, one decision in ten wrong, around the clock.
    pub const AGENT: Profile = Profile {
        handling_percent: 25,
        errors_per_mille: 100,
        hours_per_day: 24,
        from_minute: 0,
    };
    /// Agents and people on one seat, an agent drafting and a person checking: half the
    /// handling time, one decision in fifty wrong, 07:00 to 19:00.
    pub const MIXED: Profile = Profile {
        handling_percent: 50,
        errors_per_mille: 20,
        hours_per_day: 12,
        from_minute: 7 * 60,
    };
    /// A service, a system that follows fixed rules: a tenth of the handling time, one decision
    /// in a hundred wrong (a case its rules do not fit), around the clock.
    pub const SERVICE: Profile = Profile {
        handling_percent: 10,
        errors_per_mille: 10,
        hours_per_day: 24,
        from_minute: 0,
    };
    /// An ideal decider, no holder kind: the load's handling time, never wrong, always present.
    pub const ALWAYS_PRESENT: Profile = Profile {
        handling_percent: 100,
        errors_per_mille: 0,
        hours_per_day: 24,
        from_minute: 0,
    };

    /// The first minute at or after `minute` inside the working hours.
    fn next_work_minute(self, minute: u32) -> u32 {
        if self.hours_per_day >= 24 {
            return minute;
        }
        let length = self.hours_per_day * 60;
        let today = minute / MINUTES_PER_DAY * MINUTES_PER_DAY + self.from_minute;
        if today >= MINUTES_PER_DAY && minute < today - MINUTES_PER_DAY + length {
            return minute;
        }
        if minute < today {
            today
        } else if minute < today + length {
            minute
        } else {
            today + MINUTES_PER_DAY
        }
    }

    /// The minute work started at `start`, inside the working hours, ends after `minutes`.
    fn finish(self, start: u32, minutes: u32) -> u32 {
        if self.hours_per_day >= 24 {
            return start + minutes;
        }
        let length = self.hours_per_day * 60;
        let (mut at, mut left) = (start, minutes);
        loop {
            let today = at / MINUTES_PER_DAY * MINUTES_PER_DAY + self.from_minute;
            let end = if at >= today {
                today + length
            } else {
                today + length - MINUTES_PER_DAY
            };
            if at + left <= end {
                return at + left;
            }
            left -= end - at;
            at = self.next_work_minute(end);
        }
    }
}

/// Who holds a position: `held_by` of a design.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeldBy {
    Human,
    Agent,
    Mixed,
    Service,
}

impl HeldBy {
    pub const ALL: [HeldBy; 4] = [HeldBy::Human, HeldBy::Agent, HeldBy::Mixed, HeldBy::Service];

    pub fn parse(name: &str) -> Option<HeldBy> {
        HeldBy::ALL.into_iter().find(|kind| kind.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            HeldBy::Human => "human",
            HeldBy::Agent => "agent",
            HeldBy::Mixed => "mixed",
            HeldBy::Service => "service",
        }
    }

    /// The default profile of this holder kind.
    pub fn profile(self) -> Profile {
        match self {
            HeldBy::Human => Profile::HUMAN,
            HeldBy::Agent => Profile::AGENT,
            HeldBy::Mixed => Profile::MIXED,
            HeldBy::Service => Profile::SERVICE,
        }
    }
}

/// The seats of the deciding position and how their holders decide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Staffing {
    pub seats: u32,
    pub profile: Profile,
}

impl Staffing {
    /// One ideal seat, always present and never wrong. The example pages ran it until they read
    /// the holder kind and the seats of the decider ([`page`]).
    pub const IDEAL: Staffing = Staffing {
        seats: 1,
        profile: Profile::ALWAYS_PRESENT,
    };
}

#[derive(Debug, PartialEq, Eq)]
pub struct InputError {
    pub field: &'static str,
    pub value: u32,
    pub min: u32,
    pub max: u32,
}

impl fmt::Display for InputError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            output,
            "{} must be between {} and {} (got {})",
            self.field, self.min, self.max, self.value
        )
    }
}

impl std::error::Error for InputError {}

#[derive(Debug, PartialEq, Serialize)]
pub struct Simulation {
    pub arrived: u32,
    pub completed: u32,
    pub pending: u32,
    /// Arrival to handling start, averaged over completed requests.
    pub mean_wait_minutes: Option<f64>,
    pub daily: Vec<Day>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Day {
    /// One-based simulation day.
    pub day: u32,
    pub arrivals: u32,
    pub completions: u32,
    /// Arrived requests still waiting or in service at the end of this day.
    pub pending: u32,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct DaySnapshot {
    pub day: u32,
    pub arrivals: u32,
    pub completions: u32,
    pub pending: u32,
    /// Mean arrival-to-start wait for requests completed on this day.
    pub mean_wait_minutes: Option<f64>,
    /// Median arrival-to-finish latency for requests completed on this day.
    pub decision_latency_seconds: Option<u32>,
    pub total_arrived: u32,
    pub total_completed: u32,
    pub run_mean_wait_minutes: Option<f64>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct VariantMeasurement {
    pub completed: u32,
    pub pending: u32,
    /// Median arrival-to-finish latency over every completion in the experiment window.
    pub decision_latency_seconds: Option<u32>,
    /// Decisions taken wrong and handled again.
    pub reworked: u32,
    pub daily: Vec<DaySnapshot>,
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub struct DecisionRun {
    inputs: Inputs,
    profile: Profile,
    rng: Rng,
    day: u32,
    /// Ordered by the minute each request entered the queue.
    waiting: VecDeque<Request>,
    seats: Vec<Seat>,
    /// Thousandths of a wrong decision owed; each full thousand makes the next decision wrong.
    error_debt: u32,
    total_arrived: u32,
    total_completed: u32,
    total_reworked: u32,
    total_wait: u64,
}

#[derive(Clone, Copy)]
struct Request {
    arrival: u32,
    /// The minute it entered the queue: its arrival, or the end of a wrong decision.
    queued: u32,
    /// Minutes it waited in the queue before each handling so far.
    waited: u32,
}

#[derive(Default)]
struct Seat {
    free_at: u32,
    busy: Option<Handling>,
}

struct Handling {
    request: Request,
    start: u32,
    finish: u32,
}

fn validate(inputs: Inputs, staffing: Staffing) -> Result<(), InputError> {
    let profile = staffing.profile;
    for (field, value, min, max) in [
        ("requests_per_day", inputs.requests_per_day, 1, 100),
        ("handling_minutes", inputs.handling_minutes, 1, 480),
        ("days", inputs.days, 1, 90),
        ("seed", inputs.seed, 0, 1_000_000),
        ("forum_minutes", inputs.forum_minutes, 0, 525_600),
        ("seats", staffing.seats, 1, 100),
        ("handling_percent", profile.handling_percent, 1, 1000),
        ("errors_per_mille", profile.errors_per_mille, 0, 500),
        ("hours_per_day", profile.hours_per_day, 1, 24),
        ("from_minute", profile.from_minute, 0, MINUTES_PER_DAY - 1),
    ] {
        if !(min..=max).contains(&value) {
            return Err(InputError {
                field,
                value,
                min,
                max,
            });
        }
    }

    Ok(())
}

impl DecisionRun {
    /// A run with one ideal seat, [`Staffing::IDEAL`].
    pub fn new(inputs: Inputs) -> Result<Self, InputError> {
        Self::staffed(inputs, Staffing::IDEAL)
    }

    pub fn staffed(inputs: Inputs, staffing: Staffing) -> Result<Self, InputError> {
        validate(inputs, staffing)?;
        Ok(Self {
            inputs,
            profile: staffing.profile,
            rng: Rng::new(inputs.seed),
            day: 0,
            waiting: VecDeque::new(),
            seats: (0..staffing.seats).map(|_| Seat::default()).collect(),
            error_debt: 0,
            total_arrived: 0,
            total_completed: 0,
            total_reworked: 0,
            total_wait: 0,
        })
    }

    fn handling_minutes(&self) -> u32 {
        (self.inputs.handling_minutes * self.profile.handling_percent).div_ceil(100)
    }

    fn eligible(&self, queued: u32) -> u32 {
        match self.inputs.forum_minutes {
            0 => queued,
            interval => (queued / interval + 1) * interval,
        }
    }

    /// The seat whose handling ends first, and that minute.
    fn next_finish(&self) -> Option<(u32, usize)> {
        self.seats
            .iter()
            .enumerate()
            .filter_map(|(index, seat)| seat.busy.as_ref().map(|busy| (busy.finish, index)))
            .min()
    }

    /// The minute the first request in the queue can start, and on which free seat.
    fn next_start(&self) -> Option<(u32, usize)> {
        let request = self.waiting.front()?;
        let (free_at, seat) = self
            .seats
            .iter()
            .enumerate()
            .filter(|(_, seat)| seat.busy.is_none())
            .map(|(index, seat)| (seat.free_at, index))
            .min()?;
        let start = free_at.max(self.eligible(request.queued));
        Some((self.profile.next_work_minute(start), seat))
    }

    /// Ends the handling on `seat`. Returns the request when the decision is right; a wrong one
    /// goes back into the queue.
    fn complete(&mut self, seat: usize) -> Option<Request> {
        let seat = &mut self.seats[seat];
        let handling = seat.busy.take()?;
        seat.free_at = handling.finish;
        let mut request = handling.request;
        request.waited += handling.start - request.queued;
        self.error_debt += self.profile.errors_per_mille;
        if self.error_debt < 1000 {
            return Some(request);
        }
        self.error_debt -= 1000;
        self.total_reworked += 1;
        request.queued = handling.finish;
        let at = self
            .waiting
            .partition_point(|waiting| waiting.queued <= request.queued);
        self.waiting.insert(at, request);
        None
    }

    /// Advances one day. After the configured horizon, returns None without changing state.
    pub fn advance_day(&mut self) -> Option<DaySnapshot> {
        self.advance_day_collecting(&mut Vec::new())
    }

    fn advance_day_collecting(&mut self, latencies: &mut Vec<u32>) -> Option<DaySnapshot> {
        if self.day == self.inputs.days {
            return None;
        }
        let day_start = self.day * MINUTES_PER_DAY;
        let mut arrivals = Vec::with_capacity(self.inputs.requests_per_day as usize);
        for _ in 0..self.inputs.requests_per_day {
            let minute = (self.rng.draw() % u64::from(MINUTES_PER_DAY)) as u32;
            arrivals.push(day_start + minute);
        }
        arrivals.sort_unstable();
        Some(self.run_day(arrivals, latencies))
    }

    fn run_day(&mut self, arrivals: Vec<u32>, latencies: &mut Vec<u32>) -> DaySnapshot {
        let arrivals_count = arrivals.len() as u32;
        self.total_arrived += arrivals_count;
        self.waiting
            .extend(arrivals.into_iter().map(|arrival| Request {
                arrival,
                queued: arrival,
                waited: 0,
            }));

        self.day += 1;
        let day_end = self.day * MINUTES_PER_DAY;
        let mut wait = 0;
        let first_completion = latencies.len();
        let handling_minutes = self.handling_minutes();
        loop {
            let start = self.next_start().filter(|(start, _)| *start < day_end);
            match self.next_finish() {
                Some((finish, seat))
                    if finish <= day_end && start.is_none_or(|(start, _)| finish <= start) =>
                {
                    if let Some(request) = self.complete(seat) {
                        wait += u64::from(request.waited);
                        latencies.push(finish - request.arrival);
                    }
                }
                _ => {
                    let Some((start, seat)) = start else {
                        break;
                    };
                    let request = self.waiting.pop_front().expect("a request to start");
                    self.seats[seat].busy = Some(Handling {
                        request,
                        start,
                        finish: self.profile.finish(start, handling_minutes),
                    });
                }
            }
        }

        let daily_latencies = &mut latencies[first_completion..];
        let completions = daily_latencies.len() as u32;
        self.total_completed += completions;
        self.total_wait += wait;
        DaySnapshot {
            day: self.day,
            arrivals: arrivals_count,
            completions,
            pending: self.total_arrived - self.total_completed,
            mean_wait_minutes: mean_wait(wait, completions),
            decision_latency_seconds: median_latency_seconds(daily_latencies),
            total_arrived: self.total_arrived,
            total_completed: self.total_completed,
            run_mean_wait_minutes: mean_wait(self.total_wait, self.total_completed),
        }
    }
}

/// Evaluate one experiment variant using the same seeded arrivals as simulation playback, with
/// one ideal seat, [`Staffing::IDEAL`].
pub fn measure_variant(inputs: Inputs) -> Result<VariantMeasurement, InputError> {
    measure_staffed(inputs, Staffing::IDEAL)
}

/// Evaluate one variant whose decider has `staffing`. The arrivals depend on the load and the
/// seed only, so variants that differ in staffing see the same requests.
pub fn measure_staffed(
    inputs: Inputs,
    staffing: Staffing,
) -> Result<VariantMeasurement, InputError> {
    let mut run = DecisionRun::staffed(inputs, staffing)?;
    let mut latencies = Vec::new();
    let mut daily = Vec::with_capacity(inputs.days as usize);
    while let Some(snapshot) = run.advance_day_collecting(&mut latencies) {
        daily.push(snapshot);
    }
    Ok(VariantMeasurement {
        completed: run.total_completed,
        pending: run.total_arrived - run.total_completed,
        decision_latency_seconds: median_latency_seconds(&mut latencies),
        reworked: run.total_reworked,
        daily,
    })
}

/// The whole run with one ideal seat, [`Staffing::IDEAL`].
pub fn simulate(inputs: Inputs) -> Result<Simulation, InputError> {
    simulate_staffed(inputs, Staffing::IDEAL)
}

/// The whole run of a decider with `staffing`.
pub fn simulate_staffed(inputs: Inputs, staffing: Staffing) -> Result<Simulation, InputError> {
    let mut run = DecisionRun::staffed(inputs, staffing)?;
    let mut daily = Vec::with_capacity(inputs.days as usize);
    while let Some(day) = run.advance_day() {
        daily.push(Day {
            day: day.day,
            arrivals: day.arrivals,
            completions: day.completions,
            pending: day.pending,
        });
    }
    Ok(Simulation {
        arrived: run.total_arrived,
        completed: run.total_completed,
        pending: run.total_arrived - run.total_completed,
        mean_wait_minutes: mean_wait(run.total_wait, run.total_completed),
        daily,
    })
}

fn mean_wait(total: u64, completed: u32) -> Option<f64> {
    (completed > 0).then(|| total as f64 / f64::from(completed))
}

fn median_latency_seconds(latencies: &mut [u32]) -> Option<u32> {
    if latencies.is_empty() {
        return None;
    }
    latencies.sort_unstable();
    let low = latencies[(latencies.len() - 1) / 2];
    let high = latencies[latencies.len() / 2];
    Some((low + high) * 60 / 2)
}

/// SplitMix64 with the seed mixing used by AgenticSpec's simulator.
struct Rng(u64);

impl Rng {
    const STEP: u64 = 0x9E37_79B9_7F4A_7C15;

    fn new(seed: u32) -> Self {
        let mut rng = Self(u64::from(seed) ^ Self::STEP);
        rng.draw();
        rng
    }

    fn draw(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(Self::STEP);
        let z = self.0;
        let z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

impl DecisionRun {
    /// Advances one day and gives it as JSON, a [`DaySnapshot`]; none after the horizon.
    pub fn advance_day_json(&mut self) -> Result<Option<String>, String> {
        self.advance_day()
            .map(|day| serde_json::to_string(&day).map_err(|error| error.to_string()))
            .transpose()
    }
}

/// The model as the example pages call it through the wasm exports: the load, the meeting
/// interval of the route, and `held_by` and `seats` of its decider as the generated route data
/// carries them. The decider takes the default profile of its holder kind, as in
/// `orgspec simulate`. The exports only convert the error; the same functions run natively, so a
/// test compares a page with the command.
pub mod page {
    use super::{DecisionRun, HeldBy, Inputs, Staffing, measure_staffed, simulate_staffed};

    /// The staffing of a decider held by `held_by` on `seats` seats.
    pub fn staffing(held_by: &str, seats: u32) -> Result<Staffing, String> {
        let kind = HeldBy::parse(held_by).ok_or_else(|| {
            let kinds: Vec<&str> = HeldBy::ALL.iter().map(|kind| kind.name()).collect();
            format!(
                "held_by {held_by} has no profile; the model has profiles for {}",
                kinds.join(", ")
            )
        })?;
        Ok(Staffing {
            seats,
            profile: kind.profile(),
        })
    }

    /// A run that the page advances day by day.
    pub fn begin_decisions(
        requests_per_day: u32,
        handling_minutes: u32,
        days: u32,
        seed: u32,
        forum_minutes: u32,
        held_by: &str,
        seats: u32,
    ) -> Result<DecisionRun, String> {
        let inputs = Inputs {
            requests_per_day,
            handling_minutes,
            days,
            seed,
            forum_minutes,
        };
        DecisionRun::staffed(inputs, staffing(held_by, seats)?).map_err(|error| error.to_string())
    }

    /// The whole run as JSON, a [`super::Simulation`].
    pub fn simulate_decisions(
        requests_per_day: u32,
        handling_minutes: u32,
        days: u32,
        seed: u32,
        forum_minutes: u32,
        held_by: &str,
        seats: u32,
    ) -> Result<String, String> {
        let inputs = Inputs {
            requests_per_day,
            handling_minutes,
            days,
            seed,
            forum_minutes,
        };
        let result = simulate_staffed(inputs, staffing(held_by, seats)?)
            .map_err(|error| error.to_string())?;
        serde_json::to_string(&result).map_err(|error| error.to_string())
    }

    /// One variant of an experiment as JSON, a [`super::VariantMeasurement`].
    pub fn measure_variant(
        requests_per_day: u32,
        handling_minutes: u32,
        days: u32,
        seed: u32,
        forum_minutes: u32,
        held_by: &str,
        seats: u32,
    ) -> Result<String, String> {
        let inputs = Inputs {
            requests_per_day,
            handling_minutes,
            days,
            seed,
            forum_minutes,
        };
        let result = measure_staffed(inputs, staffing(held_by, seats)?)
            .map_err(|error| error.to_string())?;
        serde_json::to_string(&result).map_err(|error| error.to_string())
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn begin_decisions(
    requests_per_day: u32,
    handling_minutes: u32,
    days: u32,
    seed: u32,
    forum_minutes: u32,
    held_by: &str,
    seats: u32,
) -> Result<DecisionRun, JsError> {
    page::begin_decisions(
        requests_per_day,
        handling_minutes,
        days,
        seed,
        forum_minutes,
        held_by,
        seats,
    )
    .map_err(|error| JsError::new(&error))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
impl DecisionRun {
    #[wasm_bindgen(js_name = advance_day)]
    pub fn advance_day_js(&mut self) -> Result<Option<String>, JsError> {
        self.advance_day_json()
            .map_err(|error| JsError::new(&error))
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn simulate_decisions(
    requests_per_day: u32,
    handling_minutes: u32,
    days: u32,
    seed: u32,
    forum_minutes: u32,
    held_by: &str,
    seats: u32,
) -> Result<String, JsError> {
    page::simulate_decisions(
        requests_per_day,
        handling_minutes,
        days,
        seed,
        forum_minutes,
        held_by,
        seats,
    )
    .map_err(|error| JsError::new(&error))
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(js_name = measure_variant)]
pub fn measure_variant_json(
    requests_per_day: u32,
    handling_minutes: u32,
    days: u32,
    seed: u32,
    forum_minutes: u32,
    held_by: &str,
    seats: u32,
) -> Result<String, JsError> {
    page::measure_variant(
        requests_per_day,
        handling_minutes,
        days,
        seed,
        forum_minutes,
        held_by,
        seats,
    )
    .map_err(|error| JsError::new(&error))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs() -> Inputs {
        Inputs {
            requests_per_day: 28,
            handling_minutes: 40,
            days: 3,
            seed: 0,
            forum_minutes: 0,
        }
    }

    #[test]
    fn same_inputs_repeat_and_seed_changes_arrivals() {
        let base = inputs();
        let result = simulate(base).unwrap();
        assert_eq!(result, simulate(base).unwrap());
        assert_ne!(result, simulate(Inputs { seed: 1, ..base }).unwrap());
        assert_eq!(result.arrived, 84);
        assert_eq!(result.arrived, result.completed + result.pending);
        assert!(
            result
                .daily
                .iter()
                .all(|day| day.arrivals == base.requests_per_day)
        );
    }

    #[test]
    fn includes_completions_at_the_day_boundary_and_horizon() {
        let input = Inputs {
            handling_minutes: 60,
            days: 2,
            ..inputs()
        };
        let mut run = DecisionRun::new(input).unwrap();
        let first = run.run_day(vec![0, 1380, 1439], &mut Vec::new());
        let second = run.run_day(vec![1440, 2820, 2879], &mut Vec::new());
        assert_eq!(
            (second.total_arrived, second.total_completed, second.pending),
            (6, 5, 1)
        );
        assert_eq!(
            (first.day, first.arrivals, first.completions, first.pending),
            (1, 3, 2, 1)
        );
        assert_eq!(first.mean_wait_minutes, Some(0.0));
        assert_eq!(first.decision_latency_seconds, Some(3600));
        assert_eq!(second.mean_wait_minutes, Some(61.0 / 3.0));
        assert_eq!(second.run_mean_wait_minutes, Some(12.2));
        assert_eq!(second.decision_latency_seconds, Some(3660));
        assert!(run.advance_day().is_none());
    }

    #[test]
    fn only_requests_present_before_the_meeting_become_eligible() {
        let input = Inputs {
            handling_minutes: 50,
            days: 1,
            forum_minutes: 60,
            ..inputs()
        };
        let mut run = DecisionRun::new(input).unwrap();
        let result = run.run_day(vec![0, 60, 61, 130], &mut Vec::new());
        // Eligible at 60, 120, 120 and 180. Serial work starts at 60, 120, 170 and 220.
        assert_eq!(result.completions, 4);
        assert_eq!(result.mean_wait_minutes, Some(79.75));
    }

    #[test]
    fn averages_the_even_median_and_leaves_empty_daily_metrics_missing() {
        let mut run = DecisionRun::new(Inputs {
            handling_minutes: 1,
            days: 2,
            ..inputs()
        })
        .unwrap();
        let first = run.run_day(vec![0, 0, 1439], &mut Vec::new());
        // Two finish early, and the third finishes at the first midnight with zero wait.
        assert_eq!(first.decision_latency_seconds, Some(60));
        assert_eq!(first.mean_wait_minutes, Some(1.0 / 3.0));
        let second = run.run_day(vec![1440, 1440], &mut Vec::new());
        assert_eq!(second.decision_latency_seconds, Some(90));
        assert_eq!(second.mean_wait_minutes, Some(0.5));

        let mut run = DecisionRun::new(Inputs {
            handling_minutes: 60,
            days: 2,
            ..inputs()
        })
        .unwrap();
        let first = run.run_day(vec![0], &mut Vec::new());
        assert_eq!(first.mean_wait_minutes, Some(0.0));
        let second = run.run_day(vec![2879], &mut Vec::new());
        assert_eq!((second.completions, second.pending), (0, 1));
        assert_eq!(second.mean_wait_minutes, None);
        assert_eq!(second.decision_latency_seconds, None);
        assert_eq!(second.run_mean_wait_minutes, Some(0.0));
    }

    #[test]
    fn stepped_days_match_batch_and_keep_previous_seeded_results() {
        for (forum_minutes, completions, wait) in [
            (0, [26, 30, 28], 5825.0),
            (60, [25, 30, 28], 8520.0),
            (1440, [0, 28, 28], 68449.0),
        ] {
            let input = Inputs {
                forum_minutes,
                ..inputs()
            };
            let batch = simulate(input).unwrap();
            let mut run = DecisionRun::new(input).unwrap();
            let mut total_completed = 0;
            for (row, completed) in batch.daily.iter().zip(completions) {
                let snapshot = run.advance_day().unwrap();
                total_completed += completed;
                assert_eq!(snapshot.day, row.day);
                assert_eq!(snapshot.arrivals, row.arrivals);
                assert_eq!(snapshot.completions, row.completions);
                assert_eq!(snapshot.pending, row.pending);
                assert_eq!(snapshot.total_arrived, input.requests_per_day * row.day);
                assert_eq!(snapshot.total_completed, total_completed);
                if row.day == input.days {
                    assert_eq!(snapshot.run_mean_wait_minutes, batch.mean_wait_minutes);
                    assert_eq!(snapshot.pending, batch.pending);
                }
            }
            assert_eq!(
                batch.mean_wait_minutes,
                Some(wait / f64::from(total_completed))
            );
            assert!(run.advance_day().is_none());
        }
    }

    #[test]
    fn partial_run_draws_only_one_days_arrivals_and_retains_its_queue() {
        let input = Inputs {
            days: 90,
            forum_minutes: 1440,
            ..inputs()
        };
        let mut run = DecisionRun::new(input).unwrap();
        let mut expected_rng = Rng::new(input.seed);
        assert_eq!(run.rng.0, expected_rng.0);
        let first = run.advance_day().unwrap();
        for _ in 0..input.requests_per_day {
            expected_rng.draw();
        }
        assert_eq!(run.rng.0, expected_rng.0);
        assert_eq!(first.total_arrived, input.requests_per_day);
        assert_eq!(first.completions, 0);
        assert_eq!(first.pending, input.requests_per_day);
        assert!(
            run.waiting
                .iter()
                .all(|request| request.arrival < MINUTES_PER_DAY)
        );
        assert!(run.seats.iter().all(|seat| seat.busy.is_none()));
        assert_eq!(
            run.advance_day().unwrap().completions,
            input.requests_per_day
        );
    }

    #[test]
    fn no_mean_without_a_completion_and_max_inputs_are_bounded() {
        let input = Inputs {
            requests_per_day: 100,
            handling_minutes: 480,
            days: 90,
            seed: 1_000_000,
            forum_minutes: 525_600,
        };
        let result = simulate(input).unwrap();
        assert_eq!(
            (result.arrived, result.completed, result.pending),
            (9_000, 0, 9_000)
        );
        assert_eq!(result.mean_wait_minutes, None);
        assert_eq!(result.daily.last().unwrap().pending, 9_000);
    }

    #[test]
    fn reports_every_invalid_field() {
        let base = inputs();
        for (input, field) in [
            (
                Inputs {
                    requests_per_day: 0,
                    ..base
                },
                "requests_per_day",
            ),
            (
                Inputs {
                    requests_per_day: 101,
                    ..base
                },
                "requests_per_day",
            ),
            (
                Inputs {
                    handling_minutes: 0,
                    ..base
                },
                "handling_minutes",
            ),
            (
                Inputs {
                    handling_minutes: 481,
                    ..base
                },
                "handling_minutes",
            ),
            (Inputs { days: 0, ..base }, "days"),
            (Inputs { days: 91, ..base }, "days"),
            (
                Inputs {
                    seed: 1_000_001,
                    ..base
                },
                "seed",
            ),
            (
                Inputs {
                    forum_minutes: 525_601,
                    ..base
                },
                "forum_minutes",
            ),
        ] {
            assert_eq!(simulate(input).unwrap_err().field, field);
            assert_eq!(measure_variant(input).unwrap_err().field, field);
        }
    }

    #[test]
    fn measures_the_pooled_median_and_replays_the_same_days() {
        let input = Inputs {
            requests_per_day: 2,
            handling_minutes: 1,
            days: 4,
            seed: 42,
            forum_minutes: MINUTES_PER_DAY,
        };
        let measurement = measure_variant(input).unwrap();
        // With the daily forum the six observed latencies in minutes, in order
        // of completion, are 1423, 398, 859, 112, 1373, 37.
        assert_eq!(measurement.decision_latency_seconds, Some(37_710));
        assert_eq!((measurement.completed, measurement.pending), (6, 2));
        let mut playback = DecisionRun::new(input).unwrap();
        assert_eq!(
            measurement.daily,
            std::iter::from_fn(|| playback.advance_day()).collect::<Vec<_>>()
        );
        let batch = simulate(input).unwrap();
        assert_eq!(
            (measurement.completed, measurement.pending),
            (batch.completed, batch.pending)
        );

        // With the same arrivals, delaying service by a minute per request
        // adds one minute to the first completion and two to the second in each batch.
        let slower = measure_variant(Inputs {
            handling_minutes: 2,
            ..input
        })
        .unwrap();
        assert_eq!(slower.decision_latency_seconds, Some(37_800));
        for (before, after) in measurement.daily.iter().zip(&slower.daily) {
            assert_eq!(before.completions, after.completions);
            assert_eq!(before.arrivals, after.arrivals);
            assert_eq!(
                before.decision_latency_seconds.map(|seconds| seconds + 90),
                after.decision_latency_seconds
            );
        }
    }

    fn staffed(seats: u32, profile: Profile, handling_minutes: u32) -> DecisionRun {
        DecisionRun::staffed(
            Inputs {
                handling_minutes,
                days: 2,
                ..inputs()
            },
            Staffing { seats, profile },
        )
        .unwrap()
    }

    #[test]
    fn seats_serve_in_parallel() {
        let mut one = staffed(1, Profile::ALWAYS_PRESENT, 60);
        let serial = one.run_day(vec![0, 0, 0], &mut Vec::new());
        // One seat: starts at 0, 60 and 120.
        assert_eq!(serial.mean_wait_minutes, Some(60.0));
        assert_eq!(serial.decision_latency_seconds, Some(7200));

        let mut three = staffed(3, Profile::ALWAYS_PRESENT, 60);
        let parallel = three.run_day(vec![0, 0, 0], &mut Vec::new());
        assert_eq!(parallel.completions, 3);
        assert_eq!(parallel.mean_wait_minutes, Some(0.0));
        assert_eq!(parallel.decision_latency_seconds, Some(3600));
    }

    #[test]
    fn a_seat_works_only_in_its_hours_and_resumes_the_next_day() {
        let human = Profile {
            errors_per_mille: 0,
            ..Profile::HUMAN
        };
        assert_eq!((human.from_minute, human.hours_per_day), (540, 8));
        let mut run = staffed(1, human, 60);
        // Waits for 09:00; the second starts at 16:30, stops at 17:00 and ends 09:30 next day.
        let first = run.run_day(vec![0, 990], &mut Vec::new());
        assert_eq!((first.completions, first.pending), (1, 1));
        assert_eq!(first.mean_wait_minutes, Some(540.0));
        let second = run.run_day(vec![], &mut Vec::new());
        assert_eq!(second.completions, 1);
        assert_eq!(second.decision_latency_seconds, Some((2010 - 990) * 60));
        assert_eq!(second.mean_wait_minutes, Some(0.0));
    }

    #[test]
    fn an_erroneous_decision_is_handled_again_and_counted() {
        let sloppy = Profile {
            errors_per_mille: 500,
            ..Profile::ALWAYS_PRESENT
        };
        let mut run = staffed(1, sloppy, 10);
        let mut latencies = Vec::new();
        // Every second decision is wrong: the second request is decided at 20, re-queued, and
        // decided again from 20 to 30.
        let day = run.run_day(vec![0, 0], &mut latencies);
        assert_eq!(day.completions, 2);
        assert_eq!(latencies, [10, 30]);
        assert_eq!(run.total_reworked, 1);
        assert_eq!(day.mean_wait_minutes, Some(5.0));
    }

    #[test]
    fn the_holder_kind_changes_the_readings_under_one_load_and_seed() {
        let load = Inputs {
            requests_per_day: 12,
            handling_minutes: 90,
            days: 14,
            seed: 7,
            forum_minutes: 0,
        };
        let read = |held_by: HeldBy| {
            measure_staffed(
                load,
                Staffing {
                    seats: 1,
                    profile: held_by.profile(),
                },
            )
            .unwrap()
        };
        let (human, agent, mixed) = (
            read(HeldBy::Human),
            read(HeldBy::Agent),
            read(HeldBy::Mixed),
        );
        assert_eq!(human, read(HeldBy::Human));
        assert!(agent.completed > human.completed);
        assert!(agent.decision_latency_seconds < human.decision_latency_seconds);
        assert_ne!(mixed, human);
        assert_ne!(mixed, agent);
        assert!(human.reworked > 0);
        let service = read(HeldBy::Service);
        assert!(service.completed >= agent.completed);
        assert!(service.reworked < agent.reworked);
        assert_eq!(
            HeldBy::ALL.map(|kind| HeldBy::parse(kind.name())),
            [
                Some(HeldBy::Human),
                Some(HeldBy::Agent),
                Some(HeldBy::Mixed),
                Some(HeldBy::Service)
            ]
        );
        assert_eq!(HeldBy::parse("robot"), None);
    }

    #[test]
    fn the_ideal_staffing_is_one_seat_that_is_always_present_and_never_wrong() {
        let input = inputs();
        let ideal = measure_variant(input).unwrap();
        assert_eq!(ideal, measure_staffed(input, Staffing::IDEAL).unwrap());
        assert_eq!(ideal.reworked, 0);
        assert_eq!(
            Staffing::IDEAL,
            Staffing {
                seats: 1,
                profile: Profile::ALWAYS_PRESENT
            }
        );
    }

    #[test]
    fn reports_an_invalid_staffing() {
        for (staffing, field) in [
            (
                Staffing {
                    seats: 0,
                    ..Staffing::IDEAL
                },
                "seats",
            ),
            (
                Staffing {
                    seats: 101,
                    ..Staffing::IDEAL
                },
                "seats",
            ),
            (
                Staffing {
                    seats: 1,
                    profile: Profile {
                        hours_per_day: 0,
                        ..Profile::HUMAN
                    },
                },
                "hours_per_day",
            ),
            (
                Staffing {
                    seats: 1,
                    profile: Profile {
                        errors_per_mille: 501,
                        ..Profile::HUMAN
                    },
                },
                "errors_per_mille",
            ),
        ] {
            assert_eq!(
                measure_staffed(inputs(), staffing).unwrap_err().field,
                field
            );
        }
    }

    #[test]
    fn the_page_exports_run_the_holder_kind_and_the_seats_they_are_given() {
        let load = inputs();
        let Inputs {
            requests_per_day,
            handling_minutes,
            days,
            seed,
            forum_minutes,
        } = load;
        for kind in HeldBy::ALL {
            let staffing = Staffing {
                seats: 2,
                profile: kind.profile(),
            };
            let measured = page::measure_variant(
                requests_per_day,
                handling_minutes,
                days,
                seed,
                forum_minutes,
                kind.name(),
                2,
            )
            .unwrap();
            let expected = measure_staffed(load, staffing).unwrap();
            assert_eq!(measured, serde_json::to_string(&expected).unwrap());
            let whole = page::simulate_decisions(
                requests_per_day,
                handling_minutes,
                days,
                seed,
                forum_minutes,
                kind.name(),
                2,
            )
            .unwrap();
            let expected = simulate_staffed(load, staffing).unwrap();
            assert_eq!(whole, serde_json::to_string(&expected).unwrap());
            let mut run = page::begin_decisions(
                requests_per_day,
                handling_minutes,
                days,
                seed,
                forum_minutes,
                kind.name(),
                2,
            )
            .unwrap();
            let mut played = Vec::new();
            while let Some(day) = run.advance_day_json().unwrap() {
                played.push(day);
            }
            let daily: Vec<String> = measure_staffed(load, staffing)
                .unwrap()
                .daily
                .iter()
                .map(|day| serde_json::to_string(day).unwrap())
                .collect();
            assert_eq!(played, daily);
        }

        let refused = |held_by: &str, seats: u32| {
            page::measure_variant(28, 40, 3, 0, 0, held_by, seats).unwrap_err()
        };
        assert_eq!(
            refused("robot", 1),
            "held_by robot has no profile; the model has profiles for human, agent, mixed, service"
        );
        assert_eq!(
            refused("human", 0),
            "seats must be between 1 and 100 (got 0)"
        );
        assert!(page::begin_decisions(28, 40, 3, 0, 0, "agent", 101).is_err());
    }

    #[test]
    fn experiment_latency_is_absent_if_the_window_has_no_completions() {
        let measurement = measure_variant(Inputs {
            forum_minutes: 7 * MINUTES_PER_DAY,
            ..inputs()
        })
        .unwrap();
        assert_eq!((measurement.completed, measurement.pending), (0, 84));
        assert_eq!(measurement.decision_latency_seconds, None);
        assert!(
            measurement
                .daily
                .iter()
                .all(|day| day.decision_latency_seconds.is_none())
        );
    }
}
