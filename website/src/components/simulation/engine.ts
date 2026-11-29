export interface DailyResult {
  day: number;
  arrivals: number;
  completions: number;
  pending: number;
  mean_wait_minutes: number | null;
  decision_latency_seconds: number | null;
}

export interface DaySnapshot extends DailyResult {
  total_arrived: number;
  total_completed: number;
  run_mean_wait_minutes: number | null;
}

export interface SimulationResult {
  arrived: number;
  completed: number;
  pending: number;
  mean_wait_minutes: number | null;
  daily: DailyResult[];
}

export interface VariantMeasurement {
  completed: number;
  pending: number;
  decision_latency_seconds: number | null;
  daily: DailyResult[];
}

export interface DecisionRun {
  advance_day(): string | undefined;
  free(): void;
}

interface Engine {
  default(options: {module_or_path: URL}): Promise<unknown>;
  begin_decisions(rate: number, handling: number, days: number, seed: number, forumMinutes: number, heldBy: string, seats: number): DecisionRun;
  measure_variant(rate: number, handling: number, days: number, seed: number, forumMinutes: number, heldBy: string, seats: number): string;
}

const WASM_API_VERSION = '4';
const engines = new Map<string, Promise<Engine>>();

export function loadEngine(url: string): Promise<Engine> {
  const module = new URL(url, window.location.href);
  module.searchParams.set('v', WASM_API_VERSION);
  const wasm = new URL('orgspec_sim_bg.wasm', module);
  wasm.search = module.search;
  const moduleUrl = module.href;
  const cached = engines.get(moduleUrl);
  if (cached) return cached;
  const loading = import(/* webpackIgnore: true */ moduleUrl).then(async (engine: Engine) => {
    await engine.default({module_or_path: wasm});
    if (typeof engine.begin_decisions !== 'function') {
      throw new Error('The simulation engine is missing its day-by-day API.');
    }
    if (typeof engine.measure_variant !== 'function') {
      throw new Error('The simulation engine is missing its experiment API.');
    }
    return engine;
  }).catch((error: unknown) => {
    engines.delete(moduleUrl);
    throw error;
  });
  engines.set(moduleUrl, loading);
  return loading;
}
