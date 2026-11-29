import {useEffect, useId, useRef, useState, type FormEvent, type ReactNode} from 'react';
import useBaseUrl from '@docusaurus/useBaseUrl';
import useBrokenLinks from '@docusaurus/useBrokenLinks';
import {fields, holderSeats, routeLabel, supported, type DecisionRoute} from './DecisionSimulation';
import {loadEngine, type VariantMeasurement} from './engine';
import VariantComparison from './VariantComparison';
import shared from './simulation.module.css';
import styles from './experiment.module.css';

interface Candidate {
  label: string;
  handling: number;
  interval: number;
}

export type MeasuredVariant = Candidate & VariantMeasurement;

const inputKeys = ['rate', 'handling', 'days', 'seed'] as const;
type Inputs = Record<typeof inputKeys[number], string>;

interface Plan {
  signature: string;
  description: string;
  candidates: Candidate[];
  rate: number;
  days: number;
  seed: number;
  heldBy: string;
  seats: number;
}

function preferredRoute(routes: readonly DecisionRoute[]): number {
  const declared = routes.findIndex(r => supported(r) && r.cadenceVariants?.some(v => v.minutes !== r.cadenceMinutes));
  if (declared >= 0) return declared;
  const forums = routes.filter(r => r.forum !== null && supported(r));
  const [shortest] = forums.sort((a, b) => a.cadenceMinutes! - b.cadenceMinutes!);
  return shortest === undefined ? Math.max(0, routes.findIndex(supported)) : routes.indexOf(shortest);
}

function candidatesFor(route: DecisionRoute, handling: number): Candidate[] {
  if (!supported(route) || !Number.isInteger(handling) || handling < 1 || handling > fields.handling.max) return [];
  if (route.forum === null) {
    const times = new Set([handling, Math.max(1, Math.floor(handling / 2)), Math.min(fields.handling.max, handling * 2)]);
    return Array.from(times, time => ({label: time + ' min handling', handling: time, interval: 0}));
  }
  const baseline = route.cadenceMinutes!;
  const alternatives = route.cadenceVariants ?? [
    {label: '1d', minutes: 1440}, {label: '7d', minutes: 10080}, {label: '12h', minutes: 720},
  ].filter(v => v.minutes !== baseline).slice(0, 2);
  return [
    {label: 'Every ' + route.cadence, interval: baseline, handling},
    ...alternatives.filter(v => v.minutes !== baseline).map(v => ({label: 'Every ' + v.label, interval: v.minutes, handling})),
  ];
}

function ExperimentForm({routes}: {routes: readonly DecisionRoute[]}): ReactNode {
  const [index, setIndex] = useState(() => preferredRoute(routes));
  const route = routes[index];
  const [inputs, setInputs] = useState<Inputs>(() => {
    const longest = Math.max(route.cadenceMinutes ?? 0, ...(route.cadenceVariants ?? []).map(v => v.minutes));
    return {rate: '12', handling: '90', days: String(Math.min(90, Math.max(28, Math.ceil(longest / 1440) + 7))), seed: '42'};
  });
  const [plan, setPlan] = useState<Plan | null>(null);
  const [rows, setRows] = useState<MeasuredVariant[]>([]);
  const [error, setError] = useState('');
  const runButton = useRef<HTMLButtonElement>(null);
  const resultsHeading = useRef<HTMLHeadingElement>(null);
  const moduleUrl = useBaseUrl('/simulation/orgspec_sim.js');
  const signature = JSON.stringify([index, inputs]);
  const candidates = candidatesFor(route, Number(inputs.handling));
  const complete = plan !== null && rows.length === plan.candidates.length;

  useEffect(() => {
    const heading = resultsHeading.current;
    if (rows.length !== 1 || !heading || document.activeElement !== runButton.current) return;
    heading.focus({preventScroll: true});
    if (heading.getBoundingClientRect().bottom > window.innerHeight) heading.scrollIntoView({block: 'center'});
  }, [rows]);

  useEffect(() => {
    if (!plan) return;
    let cancelled = false;
    let timer: number;
    const recorded: MeasuredVariant[] = [];

    async function run() {
      if (!plan) return;
      const engine = await loadEngine(moduleUrl);
      const trial = plan;
      function measureNext() {
        if (cancelled) return;
        try {
          const candidate = trial.candidates[recorded.length];
          const result: VariantMeasurement = JSON.parse(engine.measure_variant(
            trial.rate, candidate.handling, trial.days, trial.seed, candidate.interval, trial.heldBy, trial.seats,
          ));
          recorded.push({...candidate, ...result});
          setRows([...recorded]);
          if (recorded.length < trial.candidates.length) timer = window.setTimeout(measureNext, 350);
        } catch (cause) {
          setError(cause instanceof Error ? cause.message : String(cause));
        }
      }
      measureNext();
    }
    void run().catch((cause: unknown) => {
      if (!cancelled) setError(cause instanceof Error ? cause.message : String(cause));
    });
    return () => {cancelled = true; window.clearTimeout(timer);};
  }, [moduleUrl, plan]);

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (candidates.length < 2) return;
    const {rate, handling, days, seed} = inputs;
    const terms = [routeLabel(route), route.heldBy + ', ' + holderSeats(route), days + ' days', rate + ' requests/day', 'seed ' + seed];
    if (route.forum !== null) terms.push(handling + ' min handling');
    setRows([]);
    setError('');
    setPlan({signature, description: terms.join(' · '), candidates, rate: Number(rate), days: Number(days), seed: Number(seed),
      heldBy: route.heldBy, seats: route.seats});
  }

  return (
    <div className={shared.panel}>
      <p>Which variant gives the shortest decision latency under the same workload?</p>
      <form onSubmit={submit}>
        <fieldset className={shared.fields}>
          <legend className={shared.srOnly}>Experiment inputs</legend>
          <label className={shared.field}>
            Decision route
            <select className={shared.select} value={index} onChange={event => setIndex(Number(event.currentTarget.value))}>
              {routes.map((item, i) => <option key={i} value={i}>{routeLabel(item)}</option>)}
            </select>
          </label>
          <div className={styles.plan}>
            {route.forum === null ? <p>Compare hypothetical handling times for this direct decision. The handling time you enter is the baseline.</p> :
              route.cadenceVariants !== undefined ? <p>Compare the meeting intervals declared for <code>{route.forum}</code> in this design.</p> :
              <p>Compare the meeting interval for <code>{route.forum}</code> with two hypothetical alternatives.</p>}
            {candidates.length > 0 && <ul aria-label="Planned variants" className={styles.candidates}>
              {candidates.map((candidate, i) => <li key={candidate.label}>
                {candidate.label}{i === 0 && <strong> · Baseline</strong>}
              </li>)}
            </ul>}
          </div>
          <div className={shared.inputs}>{inputKeys.map(key => (
            <label key={key} className={shared.field}>
              {fields[key].label}
              <input type="number" min={fields[key].min} max={fields[key].max} step="1" required value={inputs[key]}
                onChange={event => setInputs({...inputs, [key]: event.currentTarget.value})} />
            </label>
          ))}</div>
          <p className={shared.context}>Every variant receives the same requests at the same simulated times.</p>
          {!supported(route) && <p className={shared.error}>This route has no supported meeting interval.</p>}
          {supported(route) && candidates.length === 1 && <p className={shared.context}>This route has no other supported interval to compare.</p>}
          <button type="submit" ref={runButton} className="button button--primary" disabled={candidates.length < 2}>Run experiment</button>
        </fieldset>
      </form>
      <p role="status" className={shared.status}>
        {plan && (error ? 'Experiment stopped.' : complete ? 'Experiment complete.' :
          'Running experiment. ' + rows.length + ' of ' + plan.candidates.length + ' variants measured.')}
      </p>
      {error && <p role="alert" className={shared.error}>{error}</p>}
      {plan && plan.signature !== signature && <p className={shared.context}>Inputs changed. Run the experiment again to compare these settings.</p>}
      {plan && rows.length > 0 && <div className={shared.results}>
        <h3 ref={resultsHeading} tabIndex={-1}>Experiment results</h3>
        <p className={shared.context}>{plan.description}</p>
        <VariantComparison rows={rows} complete={complete} />
      </div>}
    </div>
  );
}

export default function DecisionExperiment({routes}: {routes: readonly DecisionRoute[]}): ReactNode {
  const id = useId();
  useBrokenLinks().collectAnchor('design-experiment');
  return (
    <section id="design-experiment" aria-labelledby={id} className={shared.section}>
      <h2 id={id}>Design experiment</h2>
      {routes.length > 0 ? <ExperimentForm key={JSON.stringify(routes)} routes={routes} /> :
        <p>This design has no decision route to compare.</p>}
    </section>
  );
}
