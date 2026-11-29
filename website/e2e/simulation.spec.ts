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
  await expect(completed).toHaveText('2');
  await expect(pending).toHaveText('0');
  await expect(panel).toBeVisible();
  expect(await panel.evaluate(element => element.getBoundingClientRect().right)).toBeLessThanOrEqual(390);
});
