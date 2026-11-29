import type {ReactNode} from 'react';
import type {SimulationResult} from './engine';
import styles from './simulation.module.css';

const format = new Intl.NumberFormat('en', {maximumFractionDigits: 1});

export default function QueueResult({result, description}: {result: SimulationResult; description: string}): ReactNode {
  const daily = result.daily;
  const peak = Math.max(0, ...daily.map(row => row.pending));
  return (
    <div className={styles.results}>
      <h3>Simulation results</h3>
      <p className={styles.context}>{description}</p>
      <dl className={styles.metrics}>
        <div><dt>Arrived</dt><dd>{format.format(result.arrived)}</dd></div>
        <div><dt>Completed</dt><dd>{format.format(result.completed)}</dd></div>
        <div><dt>Pending</dt><dd>{format.format(result.pending)}</dd></div>
        <div><dt>Mean wait</dt><dd>{result.mean_wait_minutes === null ? '—' : <>{format.format(result.mean_wait_minutes)} <small>min</small></>}</dd></div>
      </dl>
      <p className={styles.context}>
        {result.mean_wait_minutes === null ? 'No request completed within this run. ' : ''}
        Mean wait is the time from arrival to the start of handling for completed requests.
      </p>
      <figure className={styles.figure}>
        <figcaption>End-of-day backlog</figcaption>
        {peak === 0 ? <p className={styles.context}>No requests were pending at the end of any day.</p> : (
          <div role="img" aria-label={`Daily pending requests. Peak ${peak}, ending at ${result.pending}. Exact counts are in Daily values.`}>
            <div className={styles.plot}>
              <div className={styles.scale} aria-hidden="true"><span>{format.format(peak)}</span><span>0</span></div>
              <div className={styles.bars} aria-hidden="true">
                {daily.map(row => (
                  <span key={row.day} title={`Day ${row.day}: ${row.pending} pending`}
                    style={{height: `${100 * row.pending / peak}%`}} />
                ))}
              </div>
            </div>
            <div className={styles.axis} aria-hidden="true"><span>Day 1</span>{daily.length > 1 && <span>Day {daily[daily.length - 1].day}</span>}</div>
          </div>
        )}
      </figure>
      <details className={styles.disclosure}>
        <summary>Daily values</summary>
        <div className={styles.tableScroll} tabIndex={0} role="region" aria-label="Daily queue counts">
          <table>
            <caption>Requests per day</caption>
            <thead><tr>{['Day', 'Arrived', 'Completed', 'Pending'].map(label => <th key={label} scope="col">{label}</th>)}</tr></thead>
            <tbody>{daily.map(row => <tr key={row.day}><th scope="row">{row.day}</th><td>{row.arrivals}</td><td>{row.completions}</td><td>{row.pending}</td></tr>)}</tbody>
          </table>
        </div>
      </details>
    </div>
  );
}
