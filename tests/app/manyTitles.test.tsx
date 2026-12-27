import { act, screen } from '@testing-library/react';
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
  expect(await screen.findAllByRole('listitem')).toHaveLength(MANY);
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
