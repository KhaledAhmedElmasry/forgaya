import { act, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { Watch } from '@/shared/bridge/library';
import {
  episode,
  madeUpLibrary,
  movie,
  NOTHING_NEW,
  rustAnswers,
  series,
  UNTOUCHED,
} from '../setup/rust';
import { madeUpVlc } from '../setup/vlc';
import { openApp } from './openApp';

// Without help, a window puts the last sign of an Arabic name on the wrong side of it,
// and a line that is too long loses its beginning.
const NAME = 'حكاية الميناء (2)!';
const STARTED: Watch = {
  ...UNTOUCHED,
  position: { seconds: 60, length: 6000 },
  changedAt: 9,
};
const TALE = series(
  NAME,
  2011,
  [
    {
      number: 1,
      zips: 0,
      episodes: [
        episode(1, { title: NAME, watch: STARTED }),
        episode(2, { title: NAME }),
      ],
    },
  ],
  { fileTitle: 'tale', next: { season: 1, episode: 1 }, overview: NAME },
);

function open(address: string) {
  const vlc = madeUpVlc();
  rustAnswers({
    library: () =>
      madeUpLibrary({
        movies: [{ movie: movie(NAME, 2011, { fileTitle: 'tale' }) }],
        series: [TALE],
      }),
    check_library: () => NOTHING_NEW,
    play_video: vlc.play_video,
  });
  openApp(address);
  return { vlc, user: userEvent.setup() };
}

/** Everything that shows the name and nothing else. */
const names = () => screen.getAllByText(NAME);

test.each([
  ['Home', '', 4],
  ['the shelf of movies', '#/movies', 2],
  ['the page of a movie', '#/movies/title/tale?year=2011', 1],
  // The title, what it is about, and two episodes.
  ['the page of a series', '#/series/title/tale?year=2011', 4],
  ['the page for a wrong match', '#/series/match/tale?year=2011', 1],
])('on %s, a name finds its own direction', async (_, address, count) => {
  open(address);
  await screen.findAllByText(NAME);

  expect(names()).toHaveLength(count);
  for (const name of names()) {
    expect(name).toHaveAttribute('dir', 'auto');
  }
});

test('while it plays, and for the next episode, it does too', async () => {
  const { vlc, user } = open('#/series/title/tale?year=2011');

  await user.click(await screen.findByRole('button', { name: 'Continue S1 E1' }));
  const bar = screen.getByRole('region', { name: 'Playing in VLC' });
  expect(within(bar).getByText(NAME)).toHaveAttribute('dir', 'auto');

  const next = { season: 1, episode: 2 };
  await act(async () => vlc.last().says({ kind: 'closed', isFinished: true, next }));
  const dialog = screen.getByRole('dialog');
  expect(within(dialog).getByText(NAME)).toHaveAttribute('dir', 'auto');
  // Two characters that do not show keep it together inside a sentence.
  expect(dialog.textContent).toContain(`S1 E2, \u2068${NAME}\u2069`);
});

test('an English name gets no characters that do not show', async () => {
  rustAnswers({
    library: () => madeUpLibrary({ movies: [{ movie: movie('Paper Boats', 2011) }] }),
    check_library: () => NOTHING_NEW,
  });
  openApp('#/movies/match/paperboats?year=2011');

  const back = await screen.findByRole('link', { name: 'Back to Paper Boats' });
  expect(back.textContent).toBe('Back to Paper Boats');
});
