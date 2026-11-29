// One time unit for a set of waits, scaled to the largest of them, so a reader reads "7.9 days" and not
// "680,520 s". Every place that shows waits together (a tile, a chart and its axis, a table) uses one unit.

export interface TimeUnit {
  name: string;
  seconds: number;
}

const UNITS: TimeUnit[] = [
  {name: 'days', seconds: 86_400},
  {name: 'hours', seconds: 3_600},
  {name: 'minutes', seconds: 60},
  {name: 'seconds', seconds: 1},
];

const number = new Intl.NumberFormat('en', {maximumFractionDigits: 1});

/** The largest unit in which the largest of the waits (in seconds) is at least one; seconds when there is none. */
export function unitFor(seconds: readonly (number | null | undefined)[]): TimeUnit {
  const largest = Math.max(0, ...seconds.filter((s): s is number => typeof s === 'number' && Number.isFinite(s)));
  return UNITS.find(unit => largest >= unit.seconds) ?? UNITS[UNITS.length - 1];
}

/** A wait in seconds as a number of the unit, with at most one decimal and no unit name. */
export function inUnit(seconds: number, unit: TimeUnit): string {
  return number.format(seconds / unit.seconds);
}
