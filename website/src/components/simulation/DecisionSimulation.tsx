import {useEffect, useId, useRef, useState, type FormEvent, type ReactNode} from 'react';
import useBaseUrl from '@docusaurus/useBaseUrl';
import useBrokenLinks from '@docusaurus/useBrokenLinks';
import {loadEngine, type DaySnapshot, type DecisionRun, type SimulationResult} from './engine';
import QueueResult from './QueueResult';
import styles from './simulation.module.css';

export interface DecisionRoute {
  decisionClass: string;
  decider: string;
  scope: string | null;
  mode: string | null;
  forum: string | null;
  cadence: string | null;
  cadenceMinutes: number | null;
  cadenceVariants?: {label: string; minutes: number}[];
  heldBy: string;
  seats: number;
}

export const fields = {
  rate: {label: 'Requests per day', min: 1, max: 100},
  handling: {label: 'Handling time (minutes)', min: 1, max: 480},
  days: {label: 'Duration (days)', min: 1, max: 90},
  seed: {label: 'Random seed', min: 0, max: 1_000_000},
  cadence: {label: 'Meeting interval (minutes)', min: 1, max: 525_600},
} as const;
type Field = keyof typeof fields;
type Values = Record<Field, string>;

const DAY_INTERVAL_MS = 500;
type Phase = 'loading' | 'running' | 'paused' | 'complete' | 'failed';

interface Playback {
  phase: Phase;
  days: number;
  signature: string;
  description: string;
  result: SimulationResult;
}

interface ActiveRun {
  playback: Playback;
  handle: DecisionRun | null;
  timer: number | null;
}

function clearTimer(run: ActiveRun) {
  if (run.timer !== null) {
    window.clearTimeout(run.timer);
    run.timer = null;
  }
}

function release(run: ActiveRun) {
  clearTimer(run);
  const handle = run.handle;
  run.handle = null;
  handle?.free();
}

export function supported(route: DecisionRoute): boolean {
  return route.forum === null || (route.cadenceMinutes !== null && Number.isInteger(route.cadenceMinutes) &&
    route.cadenceMinutes >= fields.cadence.min && route.cadenceMinutes <= fields.cadence.max);
}

function firstRoute(routes: readonly DecisionRoute[]): number {
  const direct = routes.findIndex(route => route.forum === null);
  if (direct >= 0) return direct;
  let best = 0;
  let shortest = Infinity;
  for (const [index, route] of routes.entries()) {
    if (supported(route) && route.cadenceMinutes !== null && route.cadenceMinutes < shortest) {
      best = index;
      shortest = route.cadenceMinutes;
    }
  }
  return best;
}

export function holderSeats(route: DecisionRoute): string {
  return route.seats === 1 ? '1 seat' : `${route.seats} seats`;
}

export function routeLabel(route: DecisionRoute): string {
  return [`${route.decisionClass} → ${route.decider}`, route.scope && `scope: ${route.scope}`, route.forum && `forum: ${route.forum}`].filter(Boolean).join(' · ');
}

/** A crossed circle, shown on a playback control only while it is disabled: the state is not told by shade alone. */
function DisabledCue(): ReactNode {
  return (
    <svg data-disabled-cue="" className={styles.disabledCue} viewBox="0 0 16 16" width="14" height="14" aria-hidden="true" focusable="false">
      <circle cx="8" cy="8" r="6.25" fill="none" stroke="currentColor" strokeWidth="1.5" />
      <path d="M3.6 12.4 12.4 3.6" stroke="currentColor" strokeWidth="1.5" />
    </svg>
  );
}

function Form({routes}: {routes: readonly DecisionRoute[]}): ReactNode {
  const id = useId();
  const moduleUrl = useBaseUrl('/simulation/orgspec_sim.js');
  const [index, setIndex] = useState(() => firstRoute(routes));
  const route = routes[index];
  const [values, setValues] = useState<Values>(() => ({
    rate: '12', handling: '90', seed: '42',
    days: String(Math.min(90, Math.max(14, Math.ceil((route.cadenceMinutes ?? 0) / 1440) + 7))),
    cadence: String(route.cadenceMinutes ?? ''),
  }));
  const [playback, setPlayback] = useState<Playback | null>(null);
  const [error, setError] = useState('');
  const active = useRef<ActiveRun | null>(null);
  const controls = useRef<HTMLDivElement>(null);
  const focusPlayback = useRef(false);
  const signature = JSON.stringify([index, values]);
  const stale = playback !== null && playback.signature !== signature;
  const canAdvance = playback?.phase === 'running' || playback?.phase === 'paused';
  const paused = playback?.phase === 'paused';
  const endsBeforeFirstCompletion = route.forum !== null && supported(route) &&
    Number(values.days) > 0 && Number(values.cadence) > 0 &&
    Number(values.cadence) + Number(values.handling) > Number(values.days) * 1440;

  useEffect(() => () => {
    const run = active.current;
    active.current = null;
    if (run) release(run);
  }, []);

  useEffect(() => {
    if (!focusPlayback.current || playback?.phase !== 'running' || !controls.current) return;
    focusPlayback.current = false;
    const group = controls.current;
    group.focus({preventScroll: true});
    const rect = group.getBoundingClientRect();
    if (rect.top < 0 || rect.bottom > window.innerHeight) {
      group.scrollIntoView({block: 'center'});
    }
  }, [playback]);

  function select(next: number) {
    setIndex(next);
    setValues(previous => ({...previous, cadence: String(routes[next].cadenceMinutes ?? '')}));
    setError('');
  }

  function input(field: Field) {
    const {label, min, max} = fields[field];
    return (
      <label className={styles.field} key={field}>
        <span>{label}</span>
        <input type="number" min={min} max={max} step="1" required value={values[field]}
          onChange={event => {setValues({...values, [field]: event.currentTarget.value}); setError('');}} />
      </label>
    );
  }

  function publish(run: ActiveRun, phase: Phase, result = run.playback.result) {
    run.playback = {...run.playback, phase, result};
    setPlayback(run.playback);
  }

  function stop(run: ActiveRun) {
    active.current = null;
    release(run);
  }

  function fail(run: ActiveRun, cause: unknown) {
    stop(run);
    focusPlayback.current = false;
    publish(run, 'failed');
    setError(`Simulation could not run. ${cause instanceof Error ? cause.message : String(cause)}`);
  }

  function schedule(run: ActiveRun) {
    run.timer = window.setTimeout(() => {
      run.timer = null;
      if (active.current === run && run.playback.phase === 'running') advance(run);
    }, DAY_INTERVAL_MS);
  }

  function advance(run: ActiveRun, finish = false) {
    const handle = run.handle;
    if (active.current !== run || !handle) return;
    clearTimer(run);
    const {days, phase} = run.playback;
    const daily = [...run.playback.result.daily];
    const lastDay = finish ? days : daily.length + 1;
    let result = run.playback.result;
    try {
      for (let day = daily.length + 1; day <= lastDay; day++) {
        const raw = handle.advance_day();
        if (raw === undefined) throw new Error(`The simulation ended before day ${day}.`);
        const snapshot: DaySnapshot = JSON.parse(raw);
        if (snapshot.day !== day) throw new Error(`The simulation returned the wrong day for day ${day}.`);
        const {arrivals, completions, pending, mean_wait_minutes, decision_latency_seconds} = snapshot;
        daily.push({day, arrivals, completions, pending, mean_wait_minutes, decision_latency_seconds});
        result = {
          arrived: snapshot.total_arrived,
          completed: snapshot.total_completed,
          pending,
          mean_wait_minutes: snapshot.run_mean_wait_minutes,
          daily,
        };
      }
      if (lastDay === days) {
        stop(run);
        publish(run, 'complete', result);
      } else {
        publish(run, phase, result);
        if (phase === 'running') schedule(run);
      }
    } catch (cause) {
      fail(run, cause);
    }
  }

  function togglePause() {
    const run = active.current;
    if (!run) return;
    if (run.playback.phase === 'running') {
      clearTimer(run);
      publish(run, 'paused');
    } else if (run.playback.phase === 'paused') {
      publish(run, 'running');
      schedule(run);
    }
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (!supported(route)) return;
    const cadence = route.forum === null ? 0 : Number(values.cadence);
    const rate = Number(values.rate), handling = Number(values.handling), days = Number(values.days), seed = Number(values.seed);
    for (const field of Object.keys(fields) as Field[]) {
      if (field === 'cadence' && route.forum === null) continue;
      const value = Number(values[field]), {min, max, label} = fields[field];
      if (!values[field].trim() || !Number.isInteger(value) || value < min || value > max) {
        setError(`${label} must be a whole number from ${min} to ${max}.`);
        return;
      }
    }
    if (active.current) stop(active.current);
    const meeting = route.forum === null ? 'direct' : `${route.forum} every ${cadence} min`;
    const description = [`${route.decisionClass} → ${route.decider}`, route.scope && `scope: ${route.scope}`, meeting,
      `${route.heldBy}, ${holderSeats(route)}`, `${days} days`, `${rate} requests/day`, `${handling} min/request`, `seed ${seed}`].filter(Boolean).join(' · ');
    const run: ActiveRun = {
      playback: {
        phase: 'loading', days, signature, description,
        result: {arrived: 0, completed: 0, pending: 0, mean_wait_minutes: null, daily: []},
      },
      handle: null,
      timer: null,
    };
    active.current = run;
    focusPlayback.current = true;
    setPlayback(run.playback);
    setError('');
    try {
      const engine = await loadEngine(moduleUrl);
      if (active.current !== run) return;
      run.handle = engine.begin_decisions(rate, handling, days, seed, cadence, route.heldBy, route.seats);
      publish(run, 'running');
      schedule(run);
    } catch (cause) {
      if (active.current === run) fail(run, cause);
    }
  }

  return (
    <div className={styles.panel}>
      <p>Choose a route from this design and test how long requests wait for a decision.
        {' '}To compare variants side by side, <a href="#design-experiment">run a design experiment</a>.</p>
      <form onSubmit={submit}>
        <fieldset className={styles.fields}>
          <legend className={styles.srOnly}>Simulation inputs</legend>
          <label className={styles.field} htmlFor={id + '-route'}>Decision route</label>
          <select id={id + '-route'} className={styles.select} value={index} onChange={event => select(Number(event.currentTarget.value))}>
            {routes.map((choice, i) => <option key={i} value={i}>{routeLabel(choice)}</option>)}
          </select>
          <dl className={styles.route}>
            <div><dt>Decider</dt><dd><code>{route.decider}</code></dd></div>
            <div><dt>Held by</dt><dd>{route.heldBy} · {holderSeats(route)}</dd></div>
            {route.scope && <div><dt>Scope</dt><dd><code>{route.scope}</code></dd></div>}
            {route.mode && <div><dt>Decision mode</dt><dd>{route.mode}</dd></div>}
            <div><dt>Forum</dt><dd>{route.forum ? <><code>{route.forum}</code>{route.cadence && ` · ${route.cadence}`}</> : 'Direct decision'}</dd></div>
          </dl>
          <div className={styles.inputs}>
            {(['rate', 'handling', 'days', 'seed'] as const).map(input)}
            {route.forum !== null && supported(route) && input('cadence')}
          </div>
          {!supported(route) && <p className={styles.error}>This forum has no supported meeting interval in the design.</p>}
          {route.forum && supported(route) && Number(values.cadence) !== route.cadenceMinutes &&
            <p className={styles.context}>Scenario override. The design specifies {route.cadenceMinutes} minutes between meetings.</p>}
          {endsBeforeFirstCompletion && <p className={styles.context}>The run ends before the first forum decision can finish at these settings.</p>}
          <button className="button button--primary" type="submit" disabled={!supported(route)}>
            Run simulation
          </button>
        </fieldset>
      </form>
      <p role="status" aria-live="polite" className={styles.status}>
        {playback?.phase === 'loading' ? 'Loading the simulator…' :
          playback?.phase === 'running' ? 'Simulation running.' :
          playback?.phase === 'paused' ? 'Simulation paused.' :
          playback?.phase === 'complete' ? `Run complete. ${playback.result.completed} completed, ${playback.result.pending} pending.` :
          playback || error ? '' : 'No simulation has run yet.'}
      </p>
      {error && <p role="alert" className={styles.error}>{error}</p>}
      {stale && <p className={styles.context}>Inputs changed. Run again to update the results.</p>}
      {playback && (
        <>
          <div ref={controls} role="group" tabIndex={-1} aria-label="Simulation playback">
            <p className={styles.status}>Day {playback.result.daily.length} of {playback.days}</p>
            <div className={styles.playbackGroup}>
              <button type="button" className={`button ${styles.playback}`} disabled={!canAdvance}
                aria-label={paused ? 'Resume simulation' : 'Pause simulation'} onClick={togglePause}>
                <DisabledCue />{paused ? 'Resume' : 'Pause'}
              </button>
              <button type="button" className={`button ${styles.playback}`} disabled={!paused}
                onClick={() => {if (active.current?.playback.phase === 'paused') advance(active.current);}}>
                <DisabledCue />Next day
              </button>
              <button type="button" className={`button ${styles.playback}`} disabled={!canAdvance}
                onClick={() => {if (active.current?.handle) advance(active.current, true);}}>
                <DisabledCue />Finish run
              </button>
            </div>
          </div>
          <QueueResult result={playback.result} description={playback.description} days={playback.days} />
        </>
      )}
      <details className={styles.disclosure}>
        <summary>Model assumptions</summary>
        <ul>
          <li>Each 24-hour day has a fixed number of requests. The model picks a random minute across the day for each arrival, so two requests can arrive together.</li>
          <li>The random seed controls arrivals. Running the same settings and seed reproduces the result.</li>
          <li>The decider has the seats its design gives it, one when it gives none. Each seat handles one eligible request at a time, in arrival order; the seats work in parallel.</li>
          <li>The decider&apos;s <code>held_by</code> (human when the design names none) sets a stated default profile, not a measurement: human 100&nbsp;% of the handling time you set, 50 wrong decisions in 1000, 09:00 to 17:00; agent 25&nbsp;%, 100 in 1000, around the clock; mixed 50&nbsp;%, 20 in 1000, 07:00 to 19:00; service 10&nbsp;%, 10 in 1000, around the clock. A seat works only in its hours. A wrong decision goes back into the queue and is decided again.</li>
          <li>The page and <code>orgspec simulate</code> run the same model on the same route, holder and seats, so they give the same readings for one load and seed.</li>
          <li>Direct decisions are eligible on arrival. Forum decisions become eligible at the first meeting strictly after arrival. The first meeting is one interval after the run starts. Handling continues between meetings.</li>
          <li>Pending includes requests waiting or in service at day end. A request that finishes exactly at the end of the day counts as completed that day.</li>
        </ul>
      </details>
    </div>
  );
}

export default function DecisionSimulation({routes}: {routes: readonly DecisionRoute[]}): ReactNode {
  const heading = useId();
  // The examples index opens a design at this section (crates/orgspec-docs); the build checks the anchor exists.
  useBrokenLinks().collectAnchor('decision-simulation');
  return (
    <section id="decision-simulation" aria-labelledby={heading} className={styles.section}>
      <h2 id={heading}>Decision simulation</h2>
      {routes.length > 0 ? <Form key={JSON.stringify(routes)} routes={routes} /> : <p>This design has no decision route to simulate.</p>}
    </section>
  );
}
