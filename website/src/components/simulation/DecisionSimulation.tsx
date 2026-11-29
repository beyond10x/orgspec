import {useId, useRef, useState, type FormEvent, type ReactNode} from 'react';
import useBaseUrl from '@docusaurus/useBaseUrl';
import {loadEngine, type SimulationResult} from './engine';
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
}

const fields = {
  rate: {label: 'Requests per day', min: 1, max: 100},
  handling: {label: 'Handling time (minutes)', min: 1, max: 480},
  days: {label: 'Duration (days)', min: 1, max: 90},
  seed: {label: 'Random seed', min: 0, max: 1_000_000},
  cadence: {label: 'Meeting interval (minutes)', min: 1, max: 525_600},
} as const;
type Field = keyof typeof fields;
type Values = Record<Field, string>;

function supported(route: DecisionRoute): boolean {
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

function routeLabel(route: DecisionRoute): string {
  return [`${route.decisionClass} → ${route.decider}`, route.scope && `scope: ${route.scope}`, route.forum && `forum: ${route.forum}`].filter(Boolean).join(' · ');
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
  const [lastRun, setLastRun] = useState<{result: SimulationResult; signature: string; description: string} | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const running = useRef(false);
  const signature = JSON.stringify([index, values]);
  const stale = lastRun !== null && lastRun.signature !== signature;
  const endsBeforeFirstCompletion = route.forum !== null && supported(route) &&
    Number(values.days) > 0 && Number(values.cadence) > 0 &&
    Number(values.cadence) + Number(values.handling) > Number(values.days) * 1440;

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

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (running.current || !supported(route)) return;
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
    running.current = true;
    setBusy(true);
    setError('');
    try {
      const engine = await loadEngine(moduleUrl);
      const result: SimulationResult = JSON.parse(engine.simulate_decisions(rate, handling, days, seed, cadence));
      const meeting = route.forum === null ? 'direct' : `${route.forum} every ${cadence} min`;
      const description = [`${route.decisionClass} → ${route.decider}`, route.scope && `scope: ${route.scope}`, meeting,
        `${days} days`, `${rate} requests/day`, `${handling} min/request`, `seed ${seed}`].filter(Boolean).join(' · ');
      setLastRun({result, signature, description});
    } catch (cause) {
      setError(`Simulation could not run. ${cause instanceof Error ? cause.message : String(cause)}`);
    } finally {
      running.current = false;
      setBusy(false);
    }
  }

  return (
    <div className={styles.panel}>
      <p>Choose a route from this design and test how long requests wait for a decision.</p>
      <form onSubmit={submit}>
        <fieldset disabled={busy} className={styles.fields}>
          <legend className={styles.srOnly}>Simulation inputs</legend>
          <label className={styles.field} htmlFor={id + '-route'}>Decision route</label>
          <select id={id + '-route'} className={styles.select} value={index} onChange={event => select(Number(event.currentTarget.value))}>
            {routes.map((choice, i) => <option key={i} value={i}>{routeLabel(choice)}</option>)}
          </select>
          <dl className={styles.route}>
            <div><dt>Decider</dt><dd><code>{route.decider}</code></dd></div>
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
          <button className="button button--primary" type="submit" disabled={!supported(route) || busy}>
            {busy ? 'Running…' : 'Run simulation'}
          </button>
        </fieldset>
      </form>
      <p role="status" aria-live="polite" className={styles.status}>
        {busy ? 'Running the simulation in this browser…' : error ? '' : stale ? 'Inputs changed. Run again to update the results.'
          : lastRun ? `Run complete. ${lastRun.result.completed} completed, ${lastRun.result.pending} pending.` : 'No simulation has run yet.'}
      </p>
      {error && <p role="alert" className={styles.error}>{error}</p>}
      {lastRun && <QueueResult result={lastRun.result} description={lastRun.description} />}
      <details className={styles.disclosure}>
        <summary>Model assumptions</summary>
        <ul>
          <li>Each 24-hour day has a fixed number of requests. The model picks a random minute across the day for each arrival, so two requests can arrive together.</li>
          <li>The random seed controls arrivals. Running the same settings and seed reproduces the result.</li>
          <li>One decider handles one eligible request at a time, in arrival order, for the handling time you set.</li>
          <li>Direct decisions are eligible on arrival. Forum decisions become eligible at the first meeting strictly after arrival. The first meeting is one interval after the run starts. Handling continues between meetings.</li>
          <li>Pending includes requests waiting or in service at day end. A request that finishes exactly at the end of the day counts as completed that day.</li>
        </ul>
      </details>
    </div>
  );
}

export default function DecisionSimulation({routes}: {routes: readonly DecisionRoute[]}): ReactNode {
  const heading = useId();
  return (
    <section id="decision-simulation" aria-labelledby={heading} className={styles.section}>
      <h2 id={heading}>Decision simulation</h2>
      {routes.length > 0 ? <Form key={JSON.stringify(routes)} routes={routes} /> : <p>This design has no decision route to simulate.</p>}
    </section>
  );
}
