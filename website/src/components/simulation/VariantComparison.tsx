import {useId, useState, type ReactNode} from 'react';
import type {MeasuredVariant} from './DecisionExperiment';
import type {DailyResult} from './engine';
import {inUnit, unitFor, type TimeUnit} from './duration';
import styles from './experiment.module.css';
import shared from './simulation.module.css';

const metrics = {
  decision_latency_seconds: {label: 'Daily median decision latency', unit: ''},
  pending: {label: 'End-of-day backlog', unit: 'pending'},
  completions: {label: 'Daily throughput', unit: 'completed'},
} as const;
type Metric = keyof typeof metrics;
const colors = ['var(--ifm-color-primary)', 'var(--series-blue)', 'var(--series-orange)', 'var(--series-purple)'];
const dashPatterns = ['', '7 3', '2 4', '7 3 2 3'];
const number = new Intl.NumberFormat('en');
const compact = new Intl.NumberFormat('en', {notation: 'compact', maximumFractionDigits: 1});

function name(row: MeasuredVariant, index: number): string {
  return index === 0 ? row.label + ' (baseline)' : row.label;
}

function difference(value: number | null, baseline: number | null, unit: TimeUnit): string {
  if (value === null || baseline === null) return '—';
  if (value === baseline) return 'No change';
  return inUnit(Math.abs(baseline - value), unit) + ' ' + unit.name + ' ' + (value < baseline ? 'shorter' : 'longer');
}

function DailyComparison({rows}: {rows: MeasuredVariant[]}): ReactNode {
  const id = useId();
  const [metric, setMetric] = useState<Metric>('decision_latency_seconds');
  const [cursor, setCursor] = useState<number | null>(null);
  const days = rows[0].daily.length;
  const day = Math.min(cursor ?? days, days);
  // The legend states a day's values once the reader picks the day, each named by it; the run's medians are in the table.
  const inspecting = cursor !== null;
  const tick = (i: number) => days === 1 ? 50 : 100 * (i - 1) / (days - 1);
  // Waits are shown in one unit scaled to the largest of them, the same on the axis, the points and the legend.
  const time: TimeUnit | null = metric === 'decision_latency_seconds' ? unitFor(rows.flatMap(row => row.daily.map(d => d[metric]))) : null;
  const scaled = (value: number) => time ? value / time.seconds : value;
  const show = (value: number) => time ? inUnit(value, time) : number.format(value);
  const high = Math.max(1, ...rows.map(row => Math.max(0, ...row.daily.map(d => scaled(d[metric] ?? 0)))));
  const height = (value: number) => 100 * (1 - scaled(value) / high);
  const label = metrics[metric].label;
  const unit = time ? time.name : metrics[metric].unit;
  const noObservations = rows.every(row => row.daily.every(d => d[metric] === null));

  function trace(daily: DailyResult[], index: number) {
    const color = colors[index % colors.length];
    let path = '';
    const dots = daily.map((d, i) => {
      const value = d[metric];
      if (value === null) return null;
      const x = tick(d.day);
      const y = height(value);
      path += (i > 0 && daily[i - 1][metric] !== null ? 'L' : 'M') + x + ' ' + y + ' ';
      return <circle key={d.day} cx={x + '%'} cy={y + '%'} r={d.day === day ? 4 : 1.9} fill={color}>
        <title>{name(rows[index], index)} · Day {d.day} · {show(value)} {unit}</title>
      </circle>;
    });
    return <g key={index}>
      <svg viewBox="0 0 100 100" preserveAspectRatio="none" width="100%" height="100%" overflow="visible">
        <path d={path} fill="none" stroke={color} strokeWidth={index === 0 ? 2.5 : 2}
          strokeDasharray={dashPatterns[index % dashPatterns.length]} vectorEffect="non-scaling-stroke" />
      </svg>
      {dots}
    </g>;
  }

  return (
    <figure aria-labelledby={id} className={styles.comparison}>
      <figcaption id={id}>Daily KPI comparison</figcaption>
      <label className={shared.field}>Chart metric
        <select className={shared.select} value={metric} onChange={e => setMetric(e.currentTarget.value as Metric)}>
          {Object.entries(metrics).map(([key, item]) => <option key={key} value={key}>{item.label}</option>)}
        </select>
      </label>
      <div className={styles.axisUnit}>{label} ({unit})</div>
      <div className={styles.chart} aria-hidden="true">
        <div className={styles.scale}>{!noObservations && <><span>{compact.format(high)}</span><span>0</span></>}</div>
        <div className={styles.plot}>
          <svg width="100%" height="100%" focusable="false">
            {[0, 50, 100].map(y => <line key={y} x1="0%" x2="100%" y1={y + '%'} y2={y + '%'} className={styles.gridLine} />)}
            <line x1={tick(day) + '%'} x2={tick(day) + '%'} y1="0%" y2="100%" className={styles.dayLine}/>
            {rows.map((row, i) => trace(row.daily, i))}
          </svg>
          {noObservations && <span className={styles.empty}>No completed decisions</span>}
        </div>
        <div className={styles.timeAxis}><span>Day 1</span>{days > 1 && <span>Day {days}</span>}</div>
      </div>
      <label className={styles.day}>
        <span>{inspecting ? <>Inspect day <strong>{day}</strong></> : 'Inspect a day'}</span>
        <input aria-label="Inspect day" type="range" min={1} max={days} value={day} disabled={days === 1}
          onChange={e => setCursor(Number(e.currentTarget.value))} />
      </label>
      <ul className={styles.legend} aria-label={inspecting ? 'Variant measurements on day ' + day : 'Variants'}>
        {rows.map((row, index) => {
          const value = row.daily[day - 1][metric];
          return <li key={row.label}>
            <svg width="26" height="12" aria-hidden="true"><line x1="1" y1="6" x2="25" y2="6"
              stroke={colors[index % colors.length]} strokeWidth="3" strokeDasharray={dashPatterns[index % dashPatterns.length]}/></svg>
            <span>{name(row, index)}</span>
            {/* The value's line is kept while no day is picked, so picking one moves nothing below the legend. */}
            <strong>{inspecting && <>{'Day ' + day + ': '}<span>{value === null ? 'No completions' : show(value) + ' ' + unit}</span></>}</strong>
          </li>;
        })}
      </ul>
    </figure>
  );
}

export default function VariantComparison({rows, complete}: {rows: MeasuredVariant[]; complete: boolean}): ReactNode {
  const baseline = rows[0].decision_latency_seconds;
  const scores = rows.flatMap(row => row.decision_latency_seconds === null ? [] : [row.decision_latency_seconds]);
  const best = Math.min(...scores);
  const winners = rows.map((row, i) => row.decision_latency_seconds === best ? name(row, i) : '').filter(Boolean);
  // The outcome line and the table state latencies and their differences in one unit scaled to the largest latency.
  const unit = unitFor(scores);
  return <>
    <DailyComparison rows={rows} />
    {complete && <p className={styles.outcome}>
      {winners.length === 0 ? 'No variant completed a decision during this run.' : <>
        <strong>{winners.length === 1 ? 'Lowest whole-run median latency' : 'Tied for lowest whole-run median latency'}</strong>
        {' · ' + winners.join(', ') + ' · ' + inUnit(best, unit) + ' ' + unit.name}
        {baseline !== null && best < baseline && ' · ' + difference(best, baseline, unit) + ' than baseline'}
      </>}
    </p>}
    <div className={shared.tableScroll} role="region" aria-label="Variant measurements" tabIndex={0}>
      <table className={styles.resultsTable}>
        <caption>Variant results</caption>
        <thead><tr>{['Variant', `Whole-run median latency (${unit.name})`, 'Change from baseline', 'Completed', 'Pending', 'Rank'].map(label =>
          <th key={label} scope="col">{label}</th>)}</tr></thead>
        <tbody>{rows.map((row, index) => {
          const value = row.decision_latency_seconds;
          return <tr key={row.label}>
            <th scope="row">{name(row, index)}</th>
            <td>{value === null ? 'No completions' : inUnit(value, unit)}</td>
            <td>{index === 0 ? 'Baseline' : difference(value, baseline, unit)}</td>
            <td>{number.format(row.completed)}</td>
            <td>{number.format(row.pending)}</td>
            <td>{value === null ? 'Unranked' : 1 + scores.filter(score => score < value).length}</td>
          </tr>;
        })}</tbody>
      </table>
    </div>
    <p className={styles.note}>Rank uses the median time from arrival to completion across the whole run.
      Shorter is better. Ties share a rank. Pending requests have no latency measurement.</p>
  </>;
}
