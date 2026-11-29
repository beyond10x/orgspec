import path from 'node:path';
import {expect, test} from '@playwright/test';
import {uxDir} from '../lib/adapter';
import {checkFindings} from '../lib/findings';

// SKILL.md § 5: a test reads the findings dir and fails on a closed S1/S2 record without a regression asset.
const fixtures = path.join(__dirname, '..', 'fixtures', 'findings');

test('findings: every record of ux/findings holds the rules', () => {
  expect(checkFindings(path.join(uxDir, 'findings'))).toEqual([]);
});

test('findings: a closed S2 record without a regression asset is refused', () => {
  expect(checkFindings(path.join(fixtures, 'closed-s2-without-asset'))).toEqual([
    'UXF-001.md: a closed S2 finding needs a regression_asset that failed before its fix',
  ]);
});

test('findings: a closed S2 record with its regression asset is accepted', () => {
  expect(checkFindings(path.join(fixtures, 'closed-s2-with-asset'))).toEqual([]);
});
