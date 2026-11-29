import type {ReactNode} from 'react';
import type {SimulationResult} from './engine';
import KpiTrends from './KpiTrends';
import styles from './simulation.module.css';

const format = new Intl.NumberFormat('en', {maximumFractionDigits: 1});

export default function QueueResult({result, description, days}: {result: SimulationResult; description: string; days: number}): ReactNode {
  const daily = result.daily;
  return (
    <div className={styles.results}>
      <h3>Simulation results</h3>
      <p className={styles.context}>{description}</p>
      <KpiTrends daily={daily} days={days} />
      <dl className={styles.metrics}>
        <div><dt>Arrived</dt><dd>{format.format(result.arrived)}</dd></div>
        <div><dt>Completed</dt><dd>{format.format(result.completed)}</dd></div>
        <div><dt>Pending</dt><dd>{format.format(result.pending)}</dd></div>
        <div><dt>Mean wait</dt><dd>{result.mean_wait_minutes === null ? '—' : <>{format.format(result.mean_wait_minutes)} <small>min</small></>}</dd></div>
      </dl>
      <p className={styles.context}>
        Mean wait is the time from arrival to the start of handling for completed requests.
      </p>
      <details className={styles.disclosure}>
        <summary>Daily values</summary>
        <div className={styles.tableScroll} tabIndex={0} role="region" aria-label="Daily queue counts">
          <table>
            <caption>Requests per day</caption>
            <thead><tr>{['Day', 'Arrived', 'Completed', 'Pending', 'Decision latency (s)', 'Mean wait (min)'].map(label => <th key={label} scope="col">{label}</th>)}</tr></thead>
            <tbody>{daily.map(row => (
              <tr key={row.day}>
                <th scope="row">{row.day}</th>
                <td>{row.arrivals}</td><td>{row.completions}</td><td>{row.pending}</td>
                <td aria-label={row.decision_latency_seconds === null ? 'No completions' : undefined}>{row.decision_latency_seconds ?? '—'}</td>
                <td aria-label={row.mean_wait_minutes === null ? 'No completions' : undefined}>
                  {row.mean_wait_minutes === null ? '—' : format.format(row.mean_wait_minutes)}
                </td>
              </tr>
            ))}</tbody>
          </table>
        </div>
      </details>
    </div>
  );
}
