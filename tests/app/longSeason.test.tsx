import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import { madeUpLibrary, NOTHING_NEW, rustAnswers, season, series } from '../setup/rust';
import { openApp } from './openApp';

const MANY = 200;
const NUMBERS = Array.from({ length: MANY }, (_, index) => index + 1);

const main = () => screen.getByRole('main');
const rows = () => document.querySelectorAll('ol > li').length;
const allRows = () => waitFor(() => expect(rows()).toBe(MANY));
const inSidebar = (name: string) =>
  within(screen.getByRole('navigation', { name: 'Main' })).getByRole('link', { name });

function openLongSeries() {
  const library = madeUpLibrary({ series: [series('Tide', null, [season(1, NUMBERS)])] });
  rustAnswers({ library: () => library, check_library: () => NOTHING_NEW });
  openApp('#/series');
  return userEvent.setup();
}

/**
 * Counts the episodes that are put in a list that already shows. Those that come with
 * their list are not added one by one.
 */
function watchLater() {
  let later = 0;
  const watcher = new MutationObserver((changes) => {
    for (const { addedNodes } of changes) {
      later += [...addedNodes].filter(({ nodeName }) => nodeName === 'LI').length;
    }
  });
  watcher.observe(document.body, { childList: true, subtree: true });

  return async () => {
    await allRows();
    // The observer hears of the last ones a moment after they are there.
    await new Promise((done) => setTimeout(done));
    watcher.disconnect();
    return later;
  };
}

test('a long season shows its first episodes at once, and the rest a moment later', async () => {
  const user = openLongSeries();
  const tide = await screen.findByRole('link', { name: 'Tide' });
  const later = watchLater();

  await user.click(tide);

  const first = MANY - (await later());
  expect(first).toBeGreaterThanOrEqual(25);
  expect(first).toBeLessThan(100);
});

test('who comes back to a long season lands where they were', async () => {
  const user = openLongSeries();
  await user.click(await screen.findByRole('link', { name: 'Tide' }));
  await allRows();
  main().scrollTop = 9000;
  await user.click(inSidebar('Movies'));
  await waitFor(() => expect(rows()).toBe(0));
  const later = watchLater();

  window.history.back();

  // All of it has to be there before the page can go down to that place.
  expect(await later()).toBe(0);
  expect(main().scrollTop).toBe(9000);
});
