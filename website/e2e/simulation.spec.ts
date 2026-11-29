import {expect, test} from '@playwright/test';
import routesByExample from '../src/generated/decision-routes.json';
import sidebar from '../src/generated/sidebar.json';

for (const id of sidebar.organizations) {
  test(`run a decision from ${id}`, async ({page}) => {
    const routes = routesByExample[id as keyof typeof routesByExample];
    expect(routes).toBeDefined();
    await page.goto(`/orgspec/${id}`);
    const panel = page.getByRole('region', {name: 'Decision simulation'});
    if (routes.length === 0) {
      await expect(panel).toContainText('no decision route');
      return;
    }
    await expect(panel.getByRole('combobox', {name: 'Decision route'}).locator('option')).toHaveCount(routes.length);
    const canRun = routes.some(route => route.forum === null ||
      (typeof route.cadenceMinutes === 'number' && Number.isInteger(route.cadenceMinutes) &&
       route.cadenceMinutes >= 1 && route.cadenceMinutes <= 525_600));
    if (!canRun) {
      await expect(panel.getByRole('button', {name: 'Run simulation'})).toBeDisabled();
      return;
    }
    await panel.getByRole('spinbutton', {name: 'Requests per day'}).fill('2');
    await panel.getByRole('spinbutton', {name: 'Duration (days)'}).fill('3');
    await panel.getByRole('button', {name: 'Run simulation'}).click();
    await expect(panel.getByRole('heading', {name: 'Simulation results'})).toBeVisible();
    await expect(panel.getByRole('region', {name: 'KPI trends'})).toBeVisible();
    await panel.getByRole('button', {name: 'Finish run'}).click();
    await expect(panel.locator('dt').filter({hasText: /^Arrived$/}).locator('+ dd')).toHaveText('6');
  });
}

test('rerun the studio with its weekly forum and a direct decider on mobile', async ({page}) => {
  await page.setViewportSize({width: 390, height: 844});
  await page.goto('/orgspec/docs/organizations/studio');
  const panel = page.getByRole('region', {name: 'Decision simulation'});
  const route = panel.getByRole('combobox', {name: 'Decision route'});
  const run = panel.getByRole('button', {name: 'Run simulation'});
  const completed = panel.locator('dt').filter({hasText: /^Completed$/}).locator('+ dd');
  const pending = panel.locator('dt').filter({hasText: /^Pending$/}).locator('+ dd');
  await panel.getByRole('spinbutton', {name: 'Requests per day'}).fill('1');
  await panel.getByRole('spinbutton', {name: 'Duration (days)'}).fill('2');
  await panel.getByRole('spinbutton', {name: 'Handling time (minutes)'}).fill('1');

  await route.selectOption({label: await route.locator('option').filter({hasText: /priority/i}).innerText()});
  await expect(panel.getByRole('spinbutton', {name: 'Meeting interval (minutes)'})).toHaveValue('10080');
  await run.click();
  await expect(completed).toHaveText('0');
  await expect(pending).toHaveText('2');

  await route.selectOption({label: await route.locator('option').filter({hasText: /spend/i}).innerText()});
  await run.click();
  await expect(panel.locator('dt').filter({hasText: /^Held by$/}).locator('+ dd')).toHaveText('human · 1 seat');
  await expect(completed).toHaveText('1');
  await expect(pending).toHaveText('1');
  await expect(panel).toBeVisible();
  expect(await panel.evaluate(element => element.getBoundingClientRect().right)).toBeLessThanOrEqual(390);
});

test('KPIs accumulate by simulated day and preserve gaps before the first forum meeting', async ({page}) => {
  await page.setViewportSize({width: 390, height: 844});
  await page.goto('/orgspec/docs/organizations/studio');
  await page.clock.install();
  const panel = page.getByRole('region', {name: 'Decision simulation'});
  const route = panel.getByRole('combobox', {name: 'Decision route'});
  await route.selectOption({label: await route.locator('option').filter({hasText: /priority/i}).innerText()});
  await panel.getByLabel('Requests per day', {exact: true}).fill('1');
  await panel.getByLabel('Handling time (minutes)').fill('1');
  await panel.getByLabel('Duration (days)').fill('30');
  await panel.getByRole('button', {name: 'Run simulation'}).click();

  const trends = panel.getByRole('region', {name: 'KPI trends'});
  const backlog = trends.getByRole('figure', {name: 'End-of-day backlog'});
  const throughput = trends.getByRole('figure', {name: 'Daily throughput'});
  const latency = trends.getByRole('figure', {name: 'Decision latency'});
  await expect(backlog).toBeVisible();
  await panel.getByRole('button', {name: 'Pause simulation'}).click();
  const paused = Number(await backlog.getAttribute('data-observations'));
  expect(paused).toBeLessThan(30);
  await page.clock.fastForward(1500);
  await expect(backlog).toHaveAttribute('data-observations', String(paused));
  await panel.getByRole('button', {name: 'Next day'}).click();
  await expect(backlog).toHaveAttribute('data-observations', String(paused + 1));
  await expect(throughput).toHaveAttribute('data-observations', String(paused + 1));

  await panel.getByRole('button', {name: 'Resume simulation'}).click();
  await expect.poll(async () => Number(await throughput.getAttribute('data-observations'))).toBeGreaterThan(paused + 1);
  await panel.getByRole('button', {name: 'Finish run'}).click();
  await expect(backlog).toHaveAttribute('data-observations', '30');
  await expect(latency).toHaveAttribute('data-observations', '4');
  await panel.getByText('Daily values', {exact: true}).click();
  const table = panel.getByRole('table', {name: 'Requests per day'});
  const rows = table.locator('tbody tr');
  await expect(rows).toHaveCount(30);
  const latencyColumn = await table.getByRole('columnheader', {name: 'Decision latency (s)'})
    .evaluate(cell => (cell as HTMLTableCellElement).cellIndex);
  await expect(rows.nth(6).locator('td').nth(latencyColumn - 1)).toHaveText('—');
  await expect(rows.nth(7).locator('td').nth(latencyColumn - 1)).toContainText(/\d/);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(391);
});
