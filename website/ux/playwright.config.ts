import {execFileSync} from 'node:child_process';
import os from 'node:os';
import path from 'node:path';
import {defineConfig} from '@playwright/test';

// Keep concurrent worktree runs on separate loopback ports. Workers inherit the selected port.
const port = process.env.ORGSPEC_UX_PORT ??= execFileSync(process.execPath, [
  '-e', "const s=require('node:net').createServer(); s.listen(0,'127.0.0.1',()=>{console.log(s.address().port);s.close()})",
], {encoding: 'utf8'}).trim();
const origin = `http://127.0.0.1:${port}`;
const out = process.env.UX_OUT ?? path.join(__dirname, '.out');
const workers = Number(process.env.UX_WORKERS ?? Math.max(1, Math.min(6, os.availableParallelism() - 1)));

export default defineConfig({
  testDir: './specs',
  outputDir: path.join(out, 'test-results'),
  fullyParallel: true,
  globalTimeout: process.env.UX_MODE === 'round' ? 20 * 60_000 : 115_000,
  timeout: 60_000,
  workers,
  retries: 0,
  reportSlowTests: null,
  reporter: [['dot'], ['json', {outputFile: path.join(out, 'report.json')}]],
  use: {baseURL: origin, reducedMotion: 'reduce', serviceWorkers: 'block'},
  webServer: {
    command: `npm run serve -- --host 127.0.0.1 --port ${port} --no-open`,
    cwd: path.join(__dirname, '..'),
    url: `${origin}/orgspec/`,
    timeout: 30_000,
  },
});
