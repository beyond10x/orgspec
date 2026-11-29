import {execFileSync} from 'node:child_process';
import {defineConfig} from '@playwright/test';

// Keep concurrent worktree runs on separate loopback ports. Workers inherit the selected port.
const port = process.env.ORGSPEC_TEST_PORT ??= execFileSync(process.execPath, [
  '-e', "const s=require('node:net').createServer(); s.listen(0,'127.0.0.1',()=>{console.log(s.address().port);s.close()})",
], {encoding: 'utf8'}).trim();
const origin = `http://127.0.0.1:${port}`;

export default defineConfig({
  testDir: './e2e',
  globalTimeout: 120_000,
  timeout: 30_000,
  workers: 1,
  reportSlowTests: {max: 10, threshold: 0},
  use: {baseURL: origin},
  webServer: {
    command: `npm run serve -- --host 127.0.0.1 --port ${port} --no-open`,
    url: `${origin}/orgspec/`,
    timeout: 30_000,
  },
});
