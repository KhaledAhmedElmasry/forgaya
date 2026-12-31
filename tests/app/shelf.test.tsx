import { screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import type { Library } from '@/shared/bridge/library';
import {
  episode,
  madeUpLibrary,
  movie,
  NOTHING_NEW,
  rustAnswers,
  series,
  set,
  UNTOUCHED,
} from '../setup/rust';
import { openApp } from './openApp';

const WATCHED = { watch: { ...UNTOUCHED, watched: true } };
const STARTED = {
  watch: { ...UNTOUCHED, position: { seconds: 60, length: 600 }, changedAt: 5 },
};

const MOVIES: Partial<Library> = {
  movies: [
    { movie: movie('Amber Road', 1999, { addedAt: 10, ...WATCHED }) },
    { movie: movie('Bright Harbor', 2021, { addedAt: 30, ...STARTED }) },
    set('Lantern', [
      movie('Lantern', 2001, { addedAt: 5, ...WATCHED }),
      movie('Lantern II', 2004, { addedAt: 40, minutes: 95, overview: 'Two lamps.' }),
    ]),
    { movie: movie('The Long Ferry', 2010, { addedAt: 20 }) },
  ],
};

const one = (number: number, watched: boolean) => episode(number, watched ? WATCHED : {});
const SERIES: Partial<Library> = {
  series: [
    series('Clockwork', 2001, [{ number: 1, episodes: [one(1, true)], zips: 0 }], {
      addedAt: 1,
    }),
    series(
      'Northern Lights',
      2015,
      [{ number: 1, episodes: [one(1, true), one(2, false)], zips: 0 }],
      { addedAt: 2, next: { season: 1, episode: 2 } },
    ),
    series('Paper Town', 2008, [{ number: 1, episodes: [one(1, false)], zips: 0 }], {
      addedAt: 3,
      overview: 'A town of paper.',
      next: { season: 1, episode: 1 },
    }),
  ],
};

async function openShelf(address: string, parts: Partial<Library>) {
  const asked = rustAnswers({
    library: () => madeUpLibrary(parts),
    check_library: () => NOTHING_NEW,
    play_video: () => new Promise(() => {}),
  });
  openApp(address);
  await screen.findByRole('group', { name: 'Show' });
  return { asked, user: userEvent.setup() };
}

const cards = () =>
  within(screen.getByRole('list', { name: /movies|series/i }))
    .getAllByRole('link')
    .map((card) => card.getAttribute('aria-label'));
const feature = () => screen.getByRole('region', { name: /./ });

test('the movies start with the newest', async () => {
  await openShelf('#/movies', MOVIES);

  expect(cards()).toEqual([
    'Lantern 2 movies',
    'Bright Harbor 2021',
    'The Long Ferry 2010',
    'Amber Road 1999',
  ]);
});

test('each part of the shelf says how many it holds, and shows them', async () => {
  const { user } = await openShelf('#/movies', MOVIES);
  const choose = (name: string) => user.click(screen.getByRole('radio', { name }));

  expect(screen.getByRole('radio', { name: 'All 4' })).toBeChecked();
  await choose('Watched 1');
  expect(cards()).toEqual(['Amber Road 1999']);
  await choose('Not watched 3');
  expect(cards()).toEqual([
    'Lantern 2 movies',
    'Bright Harbor 2021',
    'The Long Ferry 2010',
  ]);
  await choose('Sets 1');
  expect(cards()).toEqual(['Lantern 2 movies']);
});

test('the order can be changed', async () => {
  const { user } = await openShelf('#/movies', MOVIES);
  const order = async (name: string) => {
    await user.click(screen.getByRole('combobox', { name: 'Order' }));
    await user.click(screen.getByRole('option', { name }));
  };

  await order('A to Z');
  expect(cards()[0]).toBe('Amber Road 1999');
  await order('Year');
  expect(cards()).toEqual([
    'Bright Harbor 2021',
    'The Long Ferry 2010',
    'Lantern 2 movies',
    'Amber Road 1999',
  ]);
});

test('what was chosen is still there after a visit to a title', async () => {
  const { user } = await openShelf('#/movies', MOVIES);

  await user.click(screen.getByRole('radio', { name: 'Watched 1' }));
  await user.click(screen.getByRole('link', { name: 'Amber Road 1999' }));
  await user.click(await screen.findByRole('link', { name: 'All movies' }));

  expect(await screen.findByRole('radio', { name: 'Watched 1' })).toBeChecked();
});

test('a part that holds nothing says so', async () => {
  const { user } = await openShelf('#/series', {
    series: [
      series('Clockwork', 2001, [{ number: 1, episodes: [one(1, false)], zips: 0 }]),
    ],
  });

  await user.click(screen.getByRole('radio', { name: 'Watched 0' }));

  expect(screen.getByText('Nothing here yet.')).toBeVisible();
});

test('there is no part for sets without a set', async () => {
  await openShelf('#/movies', { movies: [{ movie: movie('Amber Road', 1999) }] });

  expect(screen.queryByRole('radio', { name: /Sets/ })).toBeNull();
});

test('a movie that was never started is on top, also from inside a set', async () => {
  vi.spyOn(Math, 'random').mockReturnValue(0);
  const { asked, user } = await openShelf('#/movies', MOVIES);
  const names = new Set<string>();

  for (let presses = 0; presses < 3; presses += 1) {
    names.add(within(feature()).getByRole('heading').textContent ?? '');
    expect(feature()).toHaveTextContent('Not watched yet');
    await user.click(screen.getByRole('button', { name: /^Next: / }));
  }
  expect([...names].sort()).toEqual(['Lantern II', 'The Long Ferry']);

  while (within(feature()).getByRole('heading').textContent !== 'Lantern II') {
    await user.click(screen.getByRole('button', { name: /^Next: / }));
  }
  expect(feature()).toHaveTextContent('Not watched yet, 2004, 1 h 35 min');
  expect(feature()).toHaveTextContent('Two lamps.');
  expect(within(feature()).getByRole('link', { name: 'Details' })).toHaveAttribute(
    'href',
    expect.stringContaining('/movies/title/lanternii'),
  );
  await user.click(within(feature()).getByRole('button', { name: 'Play' }));
  expect(asked.at(-1)).toMatchObject({
    command: 'play_video',
    args: { request: { video: { title: { name: 'lanternii' } } } },
  });
});

test('with one movie to offer there is no other one', async () => {
  await openShelf('#/movies', { movies: [{ movie: movie('Amber Road', 1999) }] });

  expect(screen.queryByRole('button', { name: /^(Next|Before): / })).toBeNull();
});

const EIGHT = Array.from({ length: 10 }, (_, at) => ({
  movie: movie(`Reel ${at}`, 2000 + at),
}));
const onTop = () => within(feature()).getByRole('heading').textContent;
const dots = () =>
  within(screen.getByRole('group', { name: 'On top' })).getAllByRole('radio');

test('dots show how many movies take turns on top, and which one it is', async () => {
  const { user } = await openShelf('#/movies', { movies: EIGHT });
  expect(dots()).toHaveLength(8);
  expect(dots()[0]).toBeChecked();
  expect(dots()[0]).toHaveAccessibleName(onTop() ?? '');

  await user.click(screen.getByRole('button', { name: /^Next: / }));
  expect(dots()[1]).toBeChecked();
  expect(dots()[1]).toHaveAccessibleName(onTop() ?? '');

  await user.click(dots()[5] as HTMLElement);
  expect(dots()[5]).toBeChecked();
  expect(dots()[5]).toHaveAccessibleName(onTop() ?? '');
});

test('the arrows go round, so neither of them ends anywhere', async () => {
  const { user } = await openShelf('#/movies', { movies: EIGHT });
  const first = onTop();
  const arrow = (name: RegExp) => screen.getByRole('button', { name });

  await user.click(arrow(/^Before: /));
  expect(dots()[7]).toBeChecked();
  expect(arrow(/^Next: /)).toHaveAccessibleName(`Next: ${first}`);
  await user.click(arrow(/^Next: /));

  expect(onTop()).toBe(first);
  expect(arrow(/^Next: /)).toHaveFocus();
});

test('the picture is of one movie, and the last one stays under it while it comes in', async () => {
  const movies = [1, 2, 3].map((at) => ({
    movie: movie(`Reel ${at}`, 2000 + at, { backdrop: `reel-${at}.jpg` }),
  }));
  const { user } = await openShelf('#/movies', { movies });
  const pictures = () =>
    [...feature().querySelectorAll('img')].map((one) => one.src.match(/reel-\d/)?.[0]);
  const first = pictures();
  expect(first).toHaveLength(1);

  await user.click(screen.getByRole('button', { name: /^Next: / }));

  expect(pictures()).toHaveLength(2);
  expect(pictures()[0]).toBe(first[0]);
  expect(pictures()[1]).not.toBe(first[0]);
});

test('the keyboard stops once at the dots, and its arrows move them', async () => {
  const { user } = await openShelf('#/movies', { movies: EIGHT });
  dots()[0]?.focus();

  await user.keyboard('{ArrowRight}{ArrowRight}');

  expect(dots()[2]).toBeChecked();
  expect(dots()[2]).toHaveFocus();
  expect(dots()[2]).toHaveAccessibleName(onTop() ?? '');
});

test('when all is watched, a movie is offered to watch again', async () => {
  await openShelf('#/movies', {
    movies: [{ movie: movie('Amber Road', 1999, WATCHED) }],
  });

  expect(feature()).toHaveTextContent('Watch it again');
});

test('the series have the same shelf, and the one on top plays its first episode', async () => {
  const { user } = await openShelf('#/series', SERIES);

  expect(cards()).toEqual(['Paper Town 2008', 'Northern Lights 2015', 'Clockwork 2001']);
  expect(within(feature()).getByRole('heading')).toHaveTextContent('Paper Town');
  expect(feature()).toHaveTextContent('A town of paper.');
  expect(within(feature()).getByRole('button', { name: 'Play S1 E1' })).toBeVisible();
  await user.click(screen.getByRole('radio', { name: 'Not watched 2' }));
  expect(cards()).toEqual(['Paper Town 2008', 'Northern Lights 2015']);
});
