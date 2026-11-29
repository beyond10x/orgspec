//! Bounded, minute-resolution simulation of one declared decision route.
//!
//! Arrivals fall inside each day and enter one FIFO queue. An arrival at a
//! meeting time waits for the following meeting. Once eligible, a request
//! can start whenever the route is free. Completions exactly at a day's end
//! belong to that day, including the end of the simulation horizon.

use std::{collections::VecDeque, fmt};

use serde::Serialize;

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
    pub daily: Vec<DaySnapshot>,
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub struct DecisionRun {
    inputs: Inputs,
    rng: Rng,
    day: u32,
    waiting: VecDeque<u32>,
    handling: Option<Handling>,
    total_arrived: u32,
    total_completed: u32,
    total_wait: u64,
}

struct Handling {
    arrival: u32,
    start: u32,
    finish: u32,
}

fn validate(inputs: Inputs) -> Result<(), InputError> {
    for (field, value, min, max) in [
        ("requests_per_day", inputs.requests_per_day, 1, 100),
        ("handling_minutes", inputs.handling_minutes, 1, 480),
        ("days", inputs.days, 1, 90),
        ("seed", inputs.seed, 0, 1_000_000),
        ("forum_minutes", inputs.forum_minutes, 0, 525_600),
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
    pub fn new(inputs: Inputs) -> Result<Self, InputError> {
        validate(inputs)?;
        Ok(Self {
            inputs,
            rng: Rng::new(inputs.seed),
            day: 0,
            waiting: VecDeque::new(),
            handling: None,
            total_arrived: 0,
            total_completed: 0,
            total_wait: 0,
        })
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
        self.waiting.extend(arrivals);

        let mut available_at = self.day * MINUTES_PER_DAY;
        self.day += 1;
        let day_end = self.day * MINUTES_PER_DAY;
        let mut wait = 0;
        let first_completion = latencies.len();
        loop {
            if let Some(handling) = &self.handling {
                if handling.finish > day_end {
                    break;
                }
                wait += u64::from(handling.start - handling.arrival);
                latencies.push(handling.finish - handling.arrival);
                available_at = handling.finish;
                self.handling = None;
            }
            let Some(&arrival) = self.waiting.front() else {
                break;
            };
            let eligible = match self.inputs.forum_minutes {
                0 => arrival,
                interval => (arrival / interval + 1) * interval,
            };
            let start = available_at.max(eligible);
            if start >= day_end {
                break;
            }
            self.waiting.pop_front();
            self.handling = Some(Handling {
                arrival,
                start,
                finish: start + self.inputs.handling_minutes,
            });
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

/// Evaluate one experiment variant using the same seeded arrivals as simulation playback.
pub fn measure_variant(inputs: Inputs) -> Result<VariantMeasurement, InputError> {
    let mut run = DecisionRun::new(inputs)?;
    let mut latencies = Vec::new();
    let mut daily = Vec::with_capacity(inputs.days as usize);
    while let Some(snapshot) = run.advance_day_collecting(&mut latencies) {
        daily.push(snapshot);
    }
    Ok(VariantMeasurement {
        completed: run.total_completed,
        pending: run.total_arrived - run.total_completed,
        decision_latency_seconds: median_latency_seconds(&mut latencies),
        daily,
    })
}

pub fn simulate(inputs: Inputs) -> Result<Simulation, InputError> {
    let mut run = DecisionRun::new(inputs)?;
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

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn begin_decisions(
    requests_per_day: u32,
    handling_minutes: u32,
    days: u32,
    seed: u32,
    forum_minutes: u32,
) -> Result<DecisionRun, JsError> {
    Ok(DecisionRun::new(Inputs {
        requests_per_day,
        handling_minutes,
        days,
        seed,
        forum_minutes,
    })?)
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
impl DecisionRun {
    #[wasm_bindgen(js_name = advance_day)]
    pub fn advance_day_json(&mut self) -> Result<Option<String>, JsError> {
        self.advance_day()
            .map(|day| serde_json::to_string(&day).map_err(JsError::from))
            .transpose()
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
) -> Result<String, JsError> {
    let result = simulate(Inputs {
        requests_per_day,
        handling_minutes,
        days,
        seed,
        forum_minutes,
    })?;
    Ok(serde_json::to_string(&result)?)
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(js_name = measure_variant)]
pub fn measure_variant_json(
    requests_per_day: u32,
    handling_minutes: u32,
    days: u32,
    seed: u32,
    forum_minutes: u32,
) -> Result<String, JsError> {
    let result = measure_variant(Inputs {
        requests_per_day,
        handling_minutes,
        days,
        seed,
        forum_minutes,
    })?;
    Ok(serde_json::to_string(&result)?)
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
        assert!(run.waiting.iter().all(|&arrival| arrival < MINUTES_PER_DAY));
        assert!(run.handling.is_none());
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
