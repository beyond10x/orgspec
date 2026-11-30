# Trend of the documentation site UX loop

One row per round. Ratchet keys over the gating task scenarios: `.max` and `.p95` keys as the maximum, the others summed; `shift/min` sums the unrounded rates and rounds the sum (from R-04; the R-01 to R-03 rows sum rounded rates, unrounded R-02 and R-03 are 0.0006). Lower is better.

| round | date | commit | gates pass | known-failing | ratchet | actions | looks | steers | tta max | glance med | glance p95 | shift/min | read max | read med | keys |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-01 | 2026-11-29 | 3fabf3b0bad2 | 6/7 | always-visible | pass | 76 | 134 | 0 | 3 | 48 | 3 | 0.0004 | 321 | 5528 | 2940 |
| R-02 | 2026-11-29 | 7935c6ece26b | 7/7 | – | pass | 76 | 126 | 0 | 2 | 38 | 3 | 0.0004 | 321 | 5476 | 2892 |
| R-03 | 2026-11-30 | d444121bf51e | 7/7 | – | pass | 76 | 122 | 0 | 2 | 34 | 3 | 0.0006 | 321 | 5280 | 2892 |
