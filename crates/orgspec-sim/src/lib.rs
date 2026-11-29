//! Bounded, minute-resolution simulation of one declared decision route.
//!
//! Arrivals fall inside each day and enter one FIFO queue. An arrival at a
//! meeting time waits for the following meeting. Once eligible, a request
//! can start whenever the route is free. Completions exactly at a day's end
//! belong to that day, including the end of the simulation horizon.

use std::fmt;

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

pub fn simulate(inputs: Inputs) -> Result<Simulation, InputError> {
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

    let mut rng = Rng::new(inputs.seed);
    let mut arrivals = Vec::with_capacity((inputs.days * inputs.requests_per_day) as usize);
    for day in 0..inputs.days {
        let first = arrivals.len();
        for _ in 0..inputs.requests_per_day {
            let minute = (rng.draw() % u64::from(MINUTES_PER_DAY)) as u32;
            arrivals.push(day * MINUTES_PER_DAY + minute);
        }
        arrivals[first..].sort_unstable();
    }
    Ok(run_queue(inputs, arrivals))
}

fn run_queue(inputs: Inputs, arrivals: Vec<u32>) -> Simulation {
    let mut daily: Vec<Day> = (1..=inputs.days)
        .map(|day| Day {
            day,
            arrivals: 0,
            completions: 0,
            pending: 0,
        })
        .collect();
    let horizon = inputs.days * MINUTES_PER_DAY;
    let mut available_at = 0;
    let mut completed = 0;
    let mut total_wait = 0u64;
    let arrived = arrivals.len() as u32;
    for arrival in arrivals {
        daily[(arrival / MINUTES_PER_DAY) as usize].arrivals += 1;
        let eligible_at = match inputs.forum_minutes {
            0 => arrival,
            interval => (arrival / interval + 1) * interval,
        };
        let start = available_at.max(eligible_at);
        available_at = start + inputs.handling_minutes;
        if available_at <= horizon {
            daily[((available_at - 1) / MINUTES_PER_DAY) as usize].completions += 1;
            completed += 1;
            total_wait += u64::from(start - arrival);
        }
    }

    let mut pending = 0;
    for day in &mut daily {
        pending = pending + day.arrivals - day.completions;
        day.pending = pending;
    }
    Simulation {
        arrived,
        completed,
        pending,
        mean_wait_minutes: (completed > 0).then(|| total_wait as f64 / f64::from(completed)),
        daily,
    }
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
        let result = run_queue(input, vec![0, 1380, 1439, 1440, 2820, 2879]);
        assert_eq!(
            (result.arrived, result.completed, result.pending),
            (6, 5, 1)
        );
        assert_eq!(result.mean_wait_minutes, Some(12.2));
        assert_eq!(
            result.daily,
            [
                Day {
                    day: 1,
                    arrivals: 3,
                    completions: 2,
                    pending: 1
                },
                Day {
                    day: 2,
                    arrivals: 3,
                    completions: 3,
                    pending: 1
                },
            ]
        );
    }

    #[test]
    fn only_requests_present_before_the_meeting_become_eligible() {
        let input = Inputs {
            handling_minutes: 50,
            days: 1,
            forum_minutes: 60,
            ..inputs()
        };
        let result = run_queue(input, vec![0, 60, 61, 130]);
        // Eligible at 60, 120, 120 and 180. Serial work starts at 60, 120, 170 and 220.
        assert_eq!(result.completed, 4);
        assert_eq!(result.mean_wait_minutes, Some(79.75));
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
        }
    }
}
