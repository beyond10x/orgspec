import {expect, test} from '@playwright/test';

test('run the studio’s declared experiment and inspect the same day across variants', async ({page}) => {
  await page.setViewportSize({width: 390, height: 844});
  await page.goto('/orgspec/docs/blocks/12-evaluation/experiment');
  await page.getByRole('link', {name: 'Run the studio experiment'}).click();
  await expect(page).toHaveURL(/\/studio#design-experiment$/);
  const experiment = page.getByRole('region', {name: 'Design experiment', exact: true});
  await experiment.getByLabel('Requests per day').fill('1');
  await experiment.getByLabel('Handling time (minutes)').fill('1');
  await experiment.getByLabel('Duration (days)').fill('28');
  await experiment.getByRole('button', {name: 'Run experiment'}).click();
  await expect(experiment.getByRole('status')).toHaveText('Experiment complete.');

  const table = experiment.getByRole('table', {name: 'Variant results'});
  const baseline = table.getByRole('row').filter({has: page.getByRole('rowheader', {name: 'Every 7d (baseline)'})});
  const daily = table.getByRole('row').filter({has: page.getByRole('rowheader', {name: 'Every 1d', exact: true})});
  const fortnightly = table.getByRole('row').filter({has: page.getByRole('rowheader', {name: 'Every 14d'})});
  // Latencies in days, the unit of the largest (354,060 s, 73,440 s, 620,280 s; differences 280,620 s and 266,220 s).
  await expect(table.getByRole('columnheader', {name: 'Median latency (days)'})).toBeVisible();
  await expect(baseline.getByRole('cell')).toHaveText(['4.1', 'Baseline', '20', '8', '2']);
  await expect(daily.getByRole('cell')).toHaveText(['0.9', '3.2 days shorter', '27', '1', '1']);
  await expect(fortnightly.getByRole('cell')).toHaveText(['7.2', '3.1 days longer', '14', '14', '3']);

  const chart = experiment.getByRole('figure', {name: 'Daily KPI comparison'});
  await chart.getByLabel('Chart metric').selectOption({label: 'End-of-day backlog'});
  await chart.getByRole('slider', {name: 'Inspect day'}).press('Home');
  const dayOne = chart.getByRole('list', {name: 'Variant measurements on day 1'});
  await expect(dayOne.getByText('1 pending', {exact: true})).toHaveCount(3);
  await chart.getByLabel('Chart metric').selectOption({label: 'Daily median decision latency'});
  await expect(dayOne.getByText('No completions')).toHaveCount(3);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(391);

  await experiment.getByLabel('Duration (days)').fill('1');
  await expect(experiment.getByText(/Inputs changed/)).toBeVisible();
  await experiment.getByRole('button', {name: 'Run experiment'}).click();
  await expect(experiment.getByRole('status')).toHaveText('Experiment complete.');
  await expect(table.getByText('Unranked')).toHaveCount(3);
  await expect(table.getByText('No completions')).toHaveCount(3);
});

test('repeat a direct decision experiment with the same seed', async ({page}) => {
  await page.goto('/orgspec/docs/organizations/agent-shop#design-experiment');
  const experiment = page.getByRole('region', {name: 'Design experiment', exact: true});
  await expect(experiment.getByText(/hypothetical handling times/)).toBeVisible();
  await experiment.getByLabel('Duration (days)').fill('4');
  const run = experiment.getByRole('button', {name: 'Run experiment'});
  const table = experiment.getByRole('table', {name: 'Variant results'});
  await run.click();
  await expect(experiment.getByRole('status')).toHaveText('Experiment complete.');
  await expect(table.getByRole('rowheader')).toHaveText(['90 min handling (baseline)', '45 min handling', '180 min handling']);
  const first = await table.innerText();
  await run.click();
  await expect(experiment.getByRole('status')).toHaveText('Experiment complete.');
  expect(await table.innerText()).toBe(first);
});
