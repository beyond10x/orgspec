import {useId, type ReactNode} from 'react';
import Link from '@docusaurus/Link';
import type {DailyResult} from './engine';
import {unitFor, type TimeUnit} from './duration';
import styles from './simulation.module.css';

const indicators = [
  {key: 'pending', label: 'End-of-day backlog', unit: 'pending', color: 'var(--ifm-color-primary)'},
  {key: 'completions', label: 'Daily throughput', unit: 'decisions/day', color: 'var(--trend-throughput)'},
  {key: 'decision_latency_seconds', label: 'Decision latency', unit: '', color: 'var(--trend-latency)'},
] as const;

const axisFormat = new Intl.NumberFormat('en', {notation: 'compact', maximumFractionDigits: 1});
const valueFormat = new Intl.NumberFormat('en', {maximumFractionDigits: 1});

function axisMaximum(peak: number): number {
  if (peak <= 1) return 1;
  const step = 10 ** Math.floor(Math.log10(peak));
  return ([1, 2, 5, 10].find(n => n * step >= peak) ?? 10) * step;
}

type Observation = {day: number; value: number};

function Trend({daily, days, indicator}: {
  daily: DailyResult[];
  days: number;
  indicator: typeof indicators[number];
}): ReactNode {
  const id = useId();
  // Waits are shown in one unit scaled to the largest of them (days, hours, minutes or seconds), the same in the
  // tile, the axis and the points.
  const time: TimeUnit | null = indicator.key === 'decision_latency_seconds' ? unitFor(daily.map(row => row[indicator.key])) : null;
  const scaled = (value: number) => time ? value / time.seconds : value;
  const unit = time ? time.name : indicator.unit;
  const points: Observation[] = [];
  for (const row of daily) {
    const value = row[indicator.key];
    if (value !== null) points.push({day: row.day, value: scaled(value)});
  }
  const ceiling = axisMaximum(Math.max(0, ...points.map(p => p.value)));
  const x = (day: number) => 100 * (day - 0.5) / days;
  const y = (value: number) => 100 * (1 - value / ceiling);
  const path = points.map(({day, value}, i) => {
    const adjacent = i > 0 && points[i - 1].day === day - 1;
    return `${adjacent ? 'L' : 'M'}${x(day)} ${y(value)}`;
  }).join(' ');
  const current = daily[daily.length - 1];
  const lastDay = current?.day ?? 0;
  const raw = current?.[indicator.key] ?? null;
  const currentValue = raw === null ? null : scaled(raw);
  const ticks = days >= 6 ? [1, Math.round((days + 1) / 2), days] : days > 1 ? [1, days] : [1];
  const latest = points[points.length - 1];
  return (
    <figure aria-labelledby={id} data-observations={points.length} className={styles.trend}>
      <figcaption>
        <strong id={id}>{indicator.label}</strong>
        <span>{indicator.key === 'decision_latency_seconds' && 'Median '}
          <b>{currentValue === null ? '—' : valueFormat.format(currentValue)}</b> {unit}</span>
      </figcaption>
      <div className={styles.chart} aria-hidden="true">
        <div className={styles.scale}>
          {points.length > 0 && <><span>{axisFormat.format(ceiling)}</span><span>0</span></>}
        </div>
        <div className={styles.graph}>
          <svg className={styles.plot} width="100%" height="100%" focusable="false">
            {[0, 50, 100].map(height => <line key={height} x1="0%" x2="100%" y1={height + '%'} y2={height + '%'} className={styles.gridLine} />)}
            {lastDay > 0 && lastDay < days &&
              <line x1={x(lastDay) + '%'} x2={x(lastDay) + '%'} y1="0%" y2="100%" className={styles.dayLine} />}
            <svg width="100%" height="100%" viewBox="0 0 100 100" preserveAspectRatio="none" overflow="visible">
              <path d={path} fill="none" stroke={indicator.color} strokeWidth="2" vectorEffect="non-scaling-stroke" />
            </svg>
            {points.map(({day, value}) => (
              <circle key={day} cx={x(day) + '%'} cy={y(value) + '%'} r={day === lastDay ? 3 : 1.75} fill={indicator.color}>
                <title>Day {day} · {valueFormat.format(value)} {unit}</title>
              </circle>
            ))}
          </svg>
          {points.length === 0 && <span className={styles.emptyPlot}>{lastDay ? 'No completions yet' : 'Awaiting day 1'}</span>}
        </div>
        <div className={styles.timeAxis}>
          {ticks.map((day, index) => <span key={day} style={{
            left: x(day) + '%',
            transform: days === 1 || (index > 0 && index < ticks.length - 1)
              ? 'translateX(-50%)' : index === 0 ? undefined : 'translateX(-100%)',
          }}>Day {day}</span>)}
        </div>
      </div>
      <span className={styles.srOnly}>
        {latest ? `Last observation on day ${latest.day}: ${valueFormat.format(latest.value)} ${unit}.`
          : 'No observations yet.'} Exact observations are in Daily values.
      </span>
    </figure>
  );
}

export default function KpiTrends({daily, days}: {daily: DailyResult[]; days: number}): ReactNode {
  const id = useId();
  return (
    <section aria-labelledby={id} className={styles.trends}>
      <h4 id={id}>KPI trends</h4>
      <div className={styles.plots}>
        {indicators.map(indicator => <Trend key={indicator.key} indicator={indicator} daily={daily} days={days} />)}
      </div>
      <p className={styles.context}>
        Decision latency measures arrival to completion for the decisions finished that day. Days without completions leave gaps.{' '}
        <Link to="/docs/kpis-catalogue#decision_latency_seconds">Catalogue definition</Link>
      </p>
    </section>
  );
}
