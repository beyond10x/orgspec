export interface DailyResult {
  day: number;
  arrivals: number;
  completions: number;
  pending: number;
}

export interface SimulationResult {
  arrived: number;
  completed: number;
  pending: number;
  mean_wait_minutes: number | null;
  daily: DailyResult[];
}

interface Engine {
  default(): Promise<unknown>;
  simulate_decisions(rate: number, handling: number, days: number, seed: number, forumMinutes: number): string;
}

const engines = new Map<string, Promise<Engine>>();

export function loadEngine(url: string): Promise<Engine> {
  const cached = engines.get(url);
  if (cached) return cached;
  const loading = import(/* webpackIgnore: true */ url).then(async (engine: Engine) => {
    await engine.default();
    return engine;
  }).catch((error: unknown) => {
    engines.delete(url);
    throw error;
  });
  engines.set(url, loading);
  return loading;
}
