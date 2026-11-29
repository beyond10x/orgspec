# R-02: documentation site UX round

Date 2026-11-29, commit `7935c6ece26b`. Written by `ux round 2` (scripts/ux.sh). Baseline: `ux/baseline.json`; last round: R-01.

## Gates (every merge)

| gate | result | failures | findings |
|---|---|---|---|
| overflow | pass | 0 | – |
| always-visible | pass | 0 | – |
| truncation | pass | 0 | – |
| reduced-motion | pass | 0 | – |
| axe | pass | 0 | – |
| screen-only | pass | 0 | – |
| keyboard | pass | 0 | – |
| ratchet | pass | 0 | – |

## Metrics per scenario (gating viewports)

Lower is better. `(b x)`: the baseline value when it differs; `(r x)`: the last round's when it differs. Anchor tasks are marked ⚓.

| scenario | actions | looks | steers | tta max | glance med | glance p95 | shift/min | read max | read med | keys |
|---|---|---|---|---|---|---|---|---|---|---|
| agent-rule-irreversible@1280x720/dark ⚓ | 2 | 4 | 0 | 2 | 1 | 3 | 0 | 188 | 162.5 | 53 |
| agent-rule-irreversible@1280x720/light ⚓ | 2 | 4 | 0 | 2 | 1 | 3 | 0 | 188 | 162.5 | 53 |
| agent-rule-irreversible@1366x768/dark ⚓ | 2 | 4 | 0 | 2 | 1 | 3 | 0 | 196 | 166.5 | 53 |
| agent-rule-irreversible@1366x768/light ⚓ | 2 | 4 | 0 | 2 | 1 | 3 | 0 | 196 | 166.5 | 53 |
| broken-design@1280x720/dark | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 213 | 145 | 145 |
| broken-design@1280x720/light | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 213 | 145 | 145 |
| broken-design@1366x768/dark | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 247 | 168 | 145 |
| broken-design@1366x768/light | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 247 | 168 | 145 |
| delegation-block@1280x720/dark | 3 | 4 (r 6) | 0 | 1 (r 3) | 1 (r 1.5) | 2 (r 3) | 0 | 215 | 182.5 (r 184.5) | 137 (r 149) |
| delegation-block@1280x720/light | 3 | 4 (r 6) | 0 | 1 (r 3) | 1 (r 1.5) | 2 (r 3) | 0 | 215 | 182.5 (r 184.5) | 137 (r 149) |
| delegation-block@1366x768/dark | 3 | 4 (r 6) | 0 | 1 (r 3) | 1 (r 1.5) | 2 (r 3) | 0 | 233 | 189.5 (r 197.5) | 137 (r 149) |
| delegation-block@1366x768/light | 3 | 4 (r 6) | 0 | 1 (r 3) | 1 (r 1.5) | 2 (r 3) | 0 | 233 | 189.5 (r 197.5) | 137 (r 149) |
| install-linux-musl@1280x720/dark ⚓ | 2 | 3 | 0 | 1 | 1 (r 2) | 2 | 0 | 222 | 170 | 84 |
| install-linux-musl@1280x720/light ⚓ | 2 | 3 | 0 | 1 | 1 (r 2) | 2 | 0 | 222 | 170 | 84 |
| install-linux-musl@1366x768/dark ⚓ | 2 | 3 | 0 | 1 | 1 (r 2) | 2 | 0 | 227 | 175 | 84 |
| install-linux-musl@1366x768/light ⚓ | 2 | 3 | 0 | 1 | 1 (r 2) | 2 | 0 | 227 | 175 | 84 |
| kpi-catalogue@1280x720/dark | 1 | 2 | 0 | 1 | 1.5 | 2 | 0 | 181 | 129.5 | 8 |
| kpi-catalogue@1280x720/light | 1 | 2 | 0 | 1 | 1.5 | 2 | 0 | 181 | 129.5 | 8 |
| kpi-catalogue@1366x768/dark | 1 | 2 | 0 | 1 | 1.5 | 2 | 0 | 226 | 152 | 8 |
| kpi-catalogue@1366x768/light | 1 | 2 | 0 | 1 | 1.5 | 2 | 0 | 226 | 152 | 8 |
| render-design@1280x720/dark | 2 | 3 | 0 | 1 | 1 (r 2) | 2 | 0 | 302 | 170 | 89 |
| render-design@1280x720/light | 2 | 3 | 0 | 1 | 1 (r 2) | 2 | 0 | 302 | 170 | 89 |
| render-design@1366x768/dark | 2 | 3 | 0 | 1 | 1 (r 2) | 2 | 0 | 321 | 175 | 89 |
| render-design@1366x768/light | 2 | 3 | 0 | 1 | 1 (r 2) | 2 | 0 | 321 | 175 | 89 |
| studio-experiment-wait@1280x720/dark | 3 | 5 | 0 | 2 | 1 | 3 | 0 | 213 | 155 | 76 |
| studio-experiment-wait@1280x720/light | 3 | 5 | 0 | 2 | 1 | 3 | 0 | 213 | 155 | 76 |
| studio-experiment-wait@1366x768/dark | 3 | 5 | 0 | 2 | 1 | 3 | 0 | 247 | 161 | 76 |
| studio-experiment-wait@1366x768/light | 3 | 5 | 0 | 2 | 1 | 3 | 0 | 247 | 161 | 76 |
| studio-simulation@1280x720/dark | 4 | 8 | 0 | 2 | 3 | 3 | 0.0001 (b 0) | 243 | 189.5 (r 204.5) | 131 |
| studio-simulation@1280x720/light | 4 | 8 | 0 | 2 | 3 | 3 | 0.0001 (b 0) | 243 | 189.5 (r 204.5) | 131 |
| studio-simulation@1366x768/dark | 4 | 7 | 0 | 2 | 1 | 3 | 0.0001 (b 0) | 265 | 247 (r 248) | 131 |
| studio-simulation@1366x768/light | 4 | 7 | 0 | 2 | 1 | 3 | 0.0001 (b 0) | 265 | 247 (r 248) | 131 |

## Measured-only viewports (not gated)

| scenario | done | keys done | actions | looks | steers | tta max | glance med | glance p95 | shift/min | read max | read med | keys |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| agent-rule-irreversible@1024x768/dark | yes | yes | 2 | 4 | 0 | 2 | 1 | 3 | 0 | 192 | 166 | 53 |
| agent-rule-irreversible@1024x768/light | yes | yes | 2 | 4 | 0 | 2 | 1 | 3 | 0 | 192 | 166 | 53 |
| agent-rule-irreversible@1440x900/dark | yes | yes | 2 | 4 | 0 | 2 | 1 | 3 | 0 | 200 | 190 | 53 |
| agent-rule-irreversible@1440x900/light | yes | yes | 2 | 4 | 0 | 2 | 1 | 3 | 0 | 200 | 190 | 53 |
| agent-rule-irreversible@390x844/dark | yes | yes | 2 | 4 | 0 | 2 | 1 | 3 | 0 | 105 | 89.5 | 18 |
| agent-rule-irreversible@390x844/light | yes | yes | 2 | 4 | 0 | 2 | 1 | 3 | 0 | 105 | 89.5 | 18 |
| agent-rule-irreversible@768x1024/dark | yes | yes | 2 | 3 | 0 | 1 | 1 | 1 | 0 | 155 | 135 | 17 |
| agent-rule-irreversible@768x1024/light | yes | yes | 2 | 3 | 0 | 1 | 1 | 1 | 0 | 155 | 135 | 17 |
| broken-design@1024x768/dark | yes | yes | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 197 | 151 | 145 |
| broken-design@1024x768/light | yes | yes | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 197 | 151 | 145 |
| broken-design@1440x900/dark | yes | yes | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 254 | 177 | 145 |
| broken-design@1440x900/light | yes | yes | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 254 | 177 | 145 |
| broken-design@390x844/dark | yes | yes | 3 | 4 | 1 | 2 | 1 | 1 | 0 | 107 | 68 | 14 |
| broken-design@390x844/light | yes | yes | 3 | 4 | 1 | 2 | 1 | 1 | 0 | 107 | 68 | 14 |
| broken-design@768x1024/dark | yes | yes | 3 | 4 | 1 | 2 | 1 | 1 | 0 | 185 | 155 | 14 |
| broken-design@768x1024/light | yes | yes | 3 | 4 | 1 | 2 | 1 | 1 | 0 | 185 | 155 | 14 |
| delegation-block@1024x768/dark | yes | yes | 3 | 4 | 0 | 1 | 1 | 2 | 0 | 195 | 185 | 137 |
| delegation-block@1024x768/light | yes | yes | 3 | 4 | 0 | 1 | 1 | 2 | 0 | 195 | 185 | 137 |
| delegation-block@1440x900/dark | yes | yes | 3 | 4 | 0 | 1 | 1 | 2 | 0 | 250 | 227.5 | 137 |
| delegation-block@1440x900/light | yes | yes | 3 | 4 | 0 | 1 | 1 | 2 | 0 | 250 | 227.5 | 137 |
| delegation-block@390x844/dark | yes | yes | 4 | 5 | 1 | 2 | 1 | 1 | 0 | 111 | 95 | 38 |
| delegation-block@390x844/light | yes | yes | 4 | 5 | 1 | 2 | 1 | 1 | 0 | 111 | 95 | 38 |
| delegation-block@768x1024/dark | yes | yes | 4 | 5 | 1 | 2 | 1 | 1 | 0 | 177 | 163.5 | 38 |
| delegation-block@768x1024/light | yes | yes | 4 | 5 | 1 | 2 | 1 | 1 | 0 | 177 | 163.5 | 38 |
| install-linux-musl@1024x768/dark | yes | yes | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 226 | 171 | 84 |
| install-linux-musl@1024x768/light | yes | yes | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 226 | 171 | 84 |
| install-linux-musl@1440x900/dark | yes | yes | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 244 | 193 | 84 |
| install-linux-musl@1440x900/light | yes | yes | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 244 | 193 | 84 |
| install-linux-musl@390x844/dark | yes | yes | 3 | 4 | 1 | 2 | 1 | 1 | 0 | 125 | 73 | 14 |
| install-linux-musl@390x844/light | yes | yes | 3 | 4 | 1 | 2 | 1 | 1 | 0 | 125 | 73 | 14 |
| install-linux-musl@768x1024/dark | yes | yes | 3 | 4 | 1 | 2 | 1 | 1 | 0 | 183 | 155 | 14 |
| install-linux-musl@768x1024/light | yes | yes | 3 | 4 | 1 | 2 | 1 | 1 | 0 | 183 | 155 | 14 |
| kpi-catalogue@1024x768/dark | yes | yes | 1 | 2 | 0 | 1 | 1.5 | 2 | 0 | 183 | 137.5 | 8 |
| kpi-catalogue@1024x768/light | yes | yes | 1 | 2 | 0 | 1 | 1.5 | 2 | 0 | 183 | 137.5 | 8 |
| kpi-catalogue@1440x900/dark | yes | yes | 1 | 2 | 0 | 1 | 1.5 | 2 | 0 | 306 | 201 | 8 |
| kpi-catalogue@1440x900/light | yes | yes | 1 | 2 | 0 | 1 | 1.5 | 2 | 0 | 306 | 201 | 8 |
| kpi-catalogue@390x844/dark | yes | yes | 2 | 3 | 1 | 2 | 1.5 | 2 | 0 | 87 | 77.5 | 13 |
| kpi-catalogue@390x844/light | yes | yes | 2 | 3 | 1 | 2 | 1.5 | 2 | 0 | 87 | 77.5 | 13 |
| kpi-catalogue@768x1024/dark | yes | yes | 2 | 3 | 1 | 2 | 1.5 | 2 | 0 | 205 | 180 | 13 |
| kpi-catalogue@768x1024/light | yes | yes | 2 | 3 | 1 | 2 | 1.5 | 2 | 0 | 205 | 180 | 13 |
| render-design@1024x768/dark | yes | yes | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 293 | 171 | 89 |
| render-design@1024x768/light | yes | yes | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 293 | 171 | 89 |
| render-design@1440x900/dark | yes | yes | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 361 | 193 | 89 |
| render-design@1440x900/light | yes | yes | 2 | 3 | 0 | 1 | 1 | 2 | 0 | 361 | 193 | 89 |
| render-design@390x844/dark | yes | yes | 3 | 4 | 1 | 2 | 1 | 1 | 0 | 134 | 73 | 19 |
| render-design@390x844/light | yes | yes | 3 | 4 | 1 | 2 | 1 | 1 | 0 | 134 | 73 | 19 |
| render-design@768x1024/dark | yes | yes | 3 | 4 | 1 | 2 | 1 | 1 | 0 | 262 | 155 | 19 |
| render-design@768x1024/light | yes | yes | 3 | 4 | 1 | 2 | 1 | 1 | 0 | 262 | 155 | 19 |
| studio-experiment-wait@1024x768/dark | yes | yes | 3 | 6 | 0 | 2 | 2 | 3 | 0 | 197 | 150 | 76 |
| studio-experiment-wait@1024x768/light | yes | yes | 3 | 6 | 0 | 2 | 2 | 3 | 0 | 197 | 150 | 76 |
| studio-experiment-wait@1440x900/dark | yes | yes | 3 | 5 | 0 | 2 | 1 | 3 | 0 | 254 | 180 | 75 |
| studio-experiment-wait@1440x900/light | yes | yes | 3 | 5 | 0 | 2 | 1 | 3 | 0 | 254 | 180 | 75 |
| studio-experiment-wait@390x844/dark | yes | yes | 3 | 6 | 0 | 2 | 2 | 3 | 0 | 107 | 76 | 24 |
| studio-experiment-wait@390x844/light | yes | yes | 3 | 6 | 0 | 2 | 2 | 3 | 0 | 107 | 76 | 24 |
| studio-experiment-wait@768x1024/dark | yes | yes | 3 | 5 | 0 | 2 | 1 | 3 | 0 | 185 | 128 | 23 |
| studio-experiment-wait@768x1024/light | yes | yes | 3 | 5 | 0 | 2 | 1 | 3 | 0 | 185 | 128 | 23 |
| studio-simulation@1024x768/dark | yes | yes | 4 | 8 | 0 | 2 | 3 | 3 | 0.0001 | 207 | 167.5 | 132 |
| studio-simulation@1024x768/light | yes | yes | 4 | 8 | 0 | 2 | 3 | 3 | 0.0001 | 207 | 167.5 | 132 |
| studio-simulation@1440x900/dark | yes | yes | 4 | 6 | 0 | 2 | 1 | 3 | 0.0001 | 284 | 260 | 131 |
| studio-simulation@1440x900/light | yes | yes | 4 | 6 | 0 | 2 | 1 | 3 | 0.0001 | 284 | 260 | 131 |
| studio-simulation@390x844/dark | yes | yes | 4 | 8 | 0 | 2 | 3 | 3 | 0.0003 | 127 | 77.5 | 42 |
| studio-simulation@390x844/light | yes | yes | 4 | 8 | 0 | 2 | 3 | 3 | 0.0003 | 127 | 77.5 | 42 |
| studio-simulation@768x1024/dark | yes | yes | 4 | 6 | 0 | 2 | 1 | 3 | 0.0002 | 198 | 129.5 | 41 |
| studio-simulation@768x1024/light | yes | yes | 4 | 6 | 0 | 2 | 1 | 3 | 0.0002 | 198 | 129.5 | 41 |

Gate failures at the measured-only viewports (page records and task moments; not gated):

| gate | 1440x900 | 1024x768 | 768x1024 | 390x844 |
|---|---|---|---|---|
| always-visible | 0 | 0 | 296 | 296 |

## Pages

70 pages of the sitemap, 280 measured-only page records (`<page>@<viewport>`). Records with a count above 0; a gating record sums both gating viewports and both themes:

| page | counts |
|---|---|
| /orgspec/@390x844 | always_visible.count 4 |
| /orgspec/@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/0-foundation/shared@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/0-foundation/shared@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/0-foundation@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/0-foundation@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/1-party/organization@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/1-party/organization@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/1-party/party@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/1-party/party@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/1-party@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/1-party@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/10-control/obligation@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/10-control/obligation@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/10-control/responsibility@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/10-control/responsibility@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/10-control/risk@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/10-control/risk@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/10-control@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/10-control@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/11-composition/change@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/11-composition/change@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/11-composition/design@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/11-composition/design@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/11-composition/type@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/11-composition/type@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/11-composition@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/11-composition@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/12-evaluation/experiment@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/12-evaluation/experiment@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/12-evaluation/kpi@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/12-evaluation/kpi@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/12-evaluation@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/12-evaluation@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/2-structure/position@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/2-structure/position@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/2-structure/role@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/2-structure/role@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/2-structure/unit@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/2-structure/unit@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/2-structure@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/2-structure@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/3-people/assignment@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/3-people/assignment@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/3-people/competence@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/3-people/competence@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/3-people/membership@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/3-people/membership@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/3-people@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/3-people@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/4-authority/decision@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/4-authority/decision@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/4-authority/delegation@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/4-authority/delegation@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/4-authority/grant@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/4-authority/grant@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/4-authority/policy@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/4-authority/policy@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/4-authority@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/4-authority@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/5-value/offering@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/5-value/offering@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/5-value/relationship@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/5-value/relationship@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/5-value@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/5-value@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/6-direction/goal@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/6-direction/goal@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/6-direction/initiative@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/6-direction/initiative@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/6-direction@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/6-direction@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/7-resources/asset@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/7-resources/asset@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/7-resources/budget@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/7-resources/budget@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/7-resources/capacity@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/7-resources/capacity@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/7-resources@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/7-resources@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/8-work/agreement@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/8-work/agreement@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/8-work/process@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/8-work/process@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/8-work/work@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/8-work/work@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/8-work@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/8-work@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/9-coordination/channel@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/9-coordination/channel@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/9-coordination/escalation@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/9-coordination/escalation@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/9-coordination/forum@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/9-coordination/forum@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks/9-coordination@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks/9-coordination@768x1024 | always_visible.count 4 |
| /orgspec/docs/blocks@390x844 | always_visible.count 4 |
| /orgspec/docs/blocks@768x1024 | always_visible.count 4 |
| /orgspec/docs/design/building-blocks@390x844 | always_visible.count 4 |
| /orgspec/docs/design/building-blocks@768x1024 | always_visible.count 4 |
| /orgspec/docs/design/organization-types@390x844 | always_visible.count 4 |
| /orgspec/docs/design/organization-types@768x1024 | always_visible.count 4 |
| /orgspec/docs/getting-started@390x844 | always_visible.count 4 |
| /orgspec/docs/getting-started@768x1024 | always_visible.count 4 |
| /orgspec/docs/kpis-catalogue@390x844 | always_visible.count 4 |
| /orgspec/docs/kpis-catalogue@768x1024 | always_visible.count 4 |
| /orgspec/docs/organizations/agent-shop@390x844 | always_visible.count 4 |
| /orgspec/docs/organizations/agent-shop@768x1024 | always_visible.count 4 |
| /orgspec/docs/organizations/bakery-cooperative@390x844 | always_visible.count 4 |
| /orgspec/docs/organizations/bakery-cooperative@768x1024 | always_visible.count 4 |
| /orgspec/docs/organizations/clinic@390x844 | always_visible.count 4 |
| /orgspec/docs/organizations/clinic@768x1024 | always_visible.count 4 |
| /orgspec/docs/organizations/design-agency@390x844 | always_visible.count 4 |
| /orgspec/docs/organizations/design-agency@768x1024 | always_visible.count 4 |
| /orgspec/docs/organizations/library-project@390x844 | always_visible.count 4 |
| /orgspec/docs/organizations/library-project@768x1024 | always_visible.count 4 |
| /orgspec/docs/organizations/notes-company@390x844 | always_visible.count 4 |
| /orgspec/docs/organizations/notes-company@768x1024 | always_visible.count 4 |
| /orgspec/docs/organizations/studio@390x844 | always_visible.count 4 |
| /orgspec/docs/organizations/studio@768x1024 | always_visible.count 4 |
| /orgspec/docs/organizations/town-office@390x844 | always_visible.count 4 |
| /orgspec/docs/organizations/town-office@768x1024 | always_visible.count 4 |
| /orgspec/docs/organizations@390x844 | always_visible.count 4 |
| /orgspec/docs/organizations@768x1024 | always_visible.count 4 |
| /orgspec/docs/types/agent-operated@390x844 | always_visible.count 4 |
| /orgspec/docs/types/agent-operated@768x1024 | always_visible.count 4 |
| /orgspec/docs/types/cooperative@390x844 | always_visible.count 4 |
| /orgspec/docs/types/cooperative@768x1024 | always_visible.count 4 |
| /orgspec/docs/types/open-source-project@390x844 | always_visible.count 4 |
| /orgspec/docs/types/open-source-project@768x1024 | always_visible.count 4 |
| /orgspec/docs/types/product-company@390x844 | always_visible.count 4 |
| /orgspec/docs/types/product-company@768x1024 | always_visible.count 4 |
| /orgspec/docs/types/professional-services@390x844 | always_visible.count 4 |
| /orgspec/docs/types/professional-services@768x1024 | always_visible.count 4 |
| /orgspec/docs/types/regulated@390x844 | always_visible.count 4 |
| /orgspec/docs/types/regulated@768x1024 | always_visible.count 4 |
| /orgspec/docs/types@390x844 | always_visible.count 4 |
| /orgspec/docs/types@768x1024 | always_visible.count 4 |
| /orgspec/docs@390x844 | always_visible.count 4 |
| /orgspec/docs@768x1024 | always_visible.count 4 |

## Worst moments

Ranked by steps to act on the next control (1 + scrolls + steers), then glance cost, then words in view; theme light, one per task and moment.

1. studio-simulation@1366x768/light, moment 4 "after Finish run" on `/orgspec/docs/organizations/studio`: glance 3, 1 scrolls, 0 steers, 265 words in view.

   ![studio-simulation@1366x768/light moment 4](shots/worst-1-studio-simulation_1366x768_light-4.jpg)

2. studio-simulation@1280x720/light, moment 1 "after Example designs" on `/orgspec/docs/organizations`: glance 3, 1 scrolls, 0 steers, 213 words in view.

   ![studio-simulation@1280x720/light moment 1](shots/worst-2-studio-simulation_1280x720_light-1.jpg)

3. studio-experiment-wait@1366x768/light, moment 3 "after Run experiment" on `/orgspec/docs/organizations/studio`: glance 3, 1 scrolls, 0 steers, 161 words in view.

   ![studio-experiment-wait@1366x768/light moment 3](shots/worst-3-studio-experiment-wait_1366x768_light-3.jpg)

4. studio-simulation@1366x768/light, moment 2 "after studio" on `/orgspec/docs/organizations/studio`: glance 3, 1 scrolls, 0 steers, 159 words in view.

   ![studio-simulation@1366x768/light moment 2](shots/worst-4-studio-simulation_1366x768_light-2.jpg)

5. agent-rule-irreversible@1366x768/light, moment 2 "after agent-operated" on `/orgspec/docs/types/agent-operated`: glance 3, 1 scrolls, 0 steers, 150 words in view.

   ![agent-rule-irreversible@1366x768/light moment 2](shots/worst-5-agent-rule-irreversible_1366x768_light-2.jpg)


## Contact sheets

Each task's moments at 1366x768, both themes, frames 0.75 s after each moment.

- [sheet-install-linux-musl.jpg](shots/sheet-install-linux-musl.jpg)
- [sheet-agent-rule-irreversible.jpg](shots/sheet-agent-rule-irreversible.jpg)
- [sheet-studio-experiment-wait.jpg](shots/sheet-studio-experiment-wait.jpg)
- [sheet-kpi-catalogue.jpg](shots/sheet-kpi-catalogue.jpg)
- [sheet-render-design.jpg](shots/sheet-render-design.jpg)
- [sheet-delegation-block.jpg](shots/sheet-delegation-block.jpg)
- [sheet-broken-design.jpg](shots/sheet-broken-design.jpg)
- [sheet-studio-simulation.jpg](shots/sheet-studio-simulation.jpg)

## Missing inputs

- survey (no person in round 0)
- L4 keyed replay and L5 probe (not built: no paid APIs)
- review-heuristics.md and review-report.md (two review agents run after this command)
- triage.md

Recording: JSONL per task session (sessions/), from website/ux/lib/bot.ts; no rrweb, no Playwright trace. Raw results: `results/` (446 files, one per test), sessions: `sessions/` (96 files).
