import { act, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { Library } from '@/shared/bridge/library';
import {
  episode,
  madeUpLibrary,
  movie,
  NOTHING_NEW,
  rustAnswers,
  series,
} from '../setup/rust';
import { madeUpVlc } from '../setup/vlc';
import { openApp } from './openApp';

const MANY = 2000;

/** Opens a page, and counts how often a picture on it is drawn. */
function openCounting(address: string, library: Library) {
  const vlc = madeUpVlc();
  rustAnswers({
    library: () => library,
    check_library: () => NOTHING_NEW,
    play_video: vlc.play_video,
  });
  const tauri = (
    window as unknown as {
      __TAURI_INTERNALS__: { convertFileSrc: (path: string) => string };
    }
  ).__TAURI_INTERNALS__;
  const drawn = { pictures: 0 };
  tauri.convertFileSrc = (path) => {
    drawn.pictures += 1;
    return path;
  };
  openApp(address);

  const playSeconds = async (from: number, to: number) => {
    drawn.pictures = 0;
    for (let seconds = from; seconds <= to; seconds += 1) {
      const position = { seconds, length: 6000 };
      await act(async () => vlc.last().says({ kind: 'at', position }));
    }
    return drawn.pictures;
  };
  return { user: userEvent.setup(), playSeconds };
}

const cards = () => screen.getByRole('main').querySelectorAll('li');
const allCards = () =>
  waitFor(() => expect(cards().length).toBe(MANY), { timeout: 20_000 });

test('a long shelf shows its first posters at once, and the rest a moment later', async () => {
  const movies = Array.from({ length: MANY }, (_, index) => ({
    movie: movie(`Reel ${index}`, null),
  }));
  openCounting('#/movies', madeUpLibrary({ movies }));
  // Cards that come with their shelf are not added one by one, and the later ones are.
  let later = 0;
  const watcher = new MutationObserver((changes) => {
    for (const { addedNodes } of changes) {
      later += [...addedNodes].filter(({ nodeName }) => nodeName === 'LI').length;
    }
  });
  watcher.observe(document.body, { childList: true, subtree: true });

  await allCards();
  await new Promise((done) => setTimeout(done));
  watcher.disconnect();

  expect(MANY - later).toBeGreaterThanOrEqual(100);
  expect(MANY - later).toBeLessThan(300);
}, 30_000);

test('who comes back to a long shelf finds all of it at once', async () => {
  const movies = Array.from({ length: MANY }, (_, index) => ({
    movie: movie(`Reel ${index}`, null),
  }));
  const { user } = openCounting('#/movies', madeUpLibrary({ movies }));
  const main = () => screen.getByRole('main');
  await allCards();
  const last = main().querySelectorAll('a')[MANY - 1] as HTMLElement;
  main().scrollTop = 90_000;

  await user.click(last);
  await user.click(await screen.findByRole('link', { name: 'All movies' }));

  // The page goes to where it was before anything else happens.
  expect(cards().length).toBe(MANY);
  expect(main().scrollTop).toBe(90_000);
  expect(main().querySelectorAll('a')[MANY - 1]).toHaveFocus();
}, 30_000);

test('a video that plays does not draw the thousands of posters again', async () => {
  const movies = Array.from({ length: MANY }, (_, index) => ({
    movie: movie(`Reel ${index}`, null, { poster: `${index}.jpg` }),
  }));
  const { user, playSeconds } = openCounting(
    '#/movies/title/reel7',
    madeUpLibrary({ movies }),
  );
  await user.click(await screen.findByRole('button', { name: 'Play' }));
  await user.click(screen.getByRole('link', { name: 'All movies' }));
  await allCards();
  await playSeconds(1, 1);

  expect(await playSeconds(2, 60)).toBe(0);
  // After a minute its own card shows the new place. In these tests, React draws twice.
  expect(await playSeconds(61, 61)).toBeLessThanOrEqual(2);
}, 30_000);

test('a video that plays does not draw a long season again each second', async () => {
  const episodes = Array.from({ length: 200 }, (_, index) =>
    episode(index + 1, { still: `${index}.jpg` }),
  );
  const tide = series('Tide', null, [{ number: 1, zips: 0, episodes }], {
    next: { season: 1, episode: 1 },
  });
  const { user, playSeconds } = openCounting(
    '#/series/title/tide',
    madeUpLibrary({ series: [tide] }),
  );
  await user.click(await screen.findByRole('button', { name: 'Play S1 E1' }));
  await playSeconds(1, 1);

  expect(await playSeconds(2, 60)).toBe(0);
}, 30_000);
