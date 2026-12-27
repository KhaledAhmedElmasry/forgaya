import { act, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { Series, Watch } from '@/shared/bridge/library';
import {
  episode,
  madeUpLibrary,
  NOTHING_NEW,
  rustAnswers,
  season,
  series,
  UNTOUCHED,
} from '../setup/rust';
import { madeUpVlc } from '../setup/vlc';
import { openApp } from './openApp';

const WATCHED: Watch = { ...UNTOUCHED, watched: true, changedAt: 100 };
const STOPPED: Watch = {
  ...UNTOUCHED,
  position: { seconds: 1660, length: 2700 },
  changedAt: 200,
};

const HARBOUR = series(
  'Salt Harbour',
  2021,
  [
    season(0, [1]),
    {
      number: 1,
      zips: 0,
      episodes: [
        episode(1, { watch: WATCHED }),
        episode(2, { last: 3, watch: WATCHED }),
        episode(4),
      ],
    },
    {
      number: 2,
      zips: 0,
      episodes: [
        episode(1, { title: 'Slack Water', minutes: 46, watch: WATCHED }),
        episode(2, { title: 'Northern Line', minutes: 45, watch: STOPPED }),
        episode(3),
      ],
    },
    season(3, [], 2),
  ],
  {
    lastYear: 2024,
    overview: 'A ferry captain comes home.',
    next: { season: 2, episode: 2 },
  },
);

/** Opens the page of a series. `answers` can change what Rust says. */
function openPage(show: () => Series, answers: Parameters<typeof rustAnswers>[0] = {}) {
  const asked = rustAnswers({
    library: () => madeUpLibrary({ series: [show()] }),
    check_library: () => NOTHING_NEW,
    ...answers,
  });
  const { key } = show();
  const year = key.year === null ? '' : `?year=${key.year}`;
  openApp(`#/series/title/${key.name}${year}`);
  return asked;
}

const rows = (name: string) =>
  within(screen.getByRole('region', { name })).getAllByRole('listitem');
const pill = (name: string) => screen.getByRole('button', { name });

test('Series shows its posters as cards, which open the page of the series', async () => {
  rustAnswers({
    library: () => madeUpLibrary({ series: [HARBOUR, series('Tide', null, [])] }),
    check_library: () => NOTHING_NEW,
  });
  const user = userEvent.setup();
  openApp('#/series');

  const cards = await screen.findAllByRole('listitem');
  expect(cards.map((card) => card.textContent)).toEqual(['Salt Harbour2021', 'Tide']);
  await user.click(screen.getByRole('link', { name: 'Salt Harbour 2021' }));

  expect(await screen.findByText('A ferry captain comes home.')).toBeVisible();
  expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent('Salt Harbour');
});

test('the page says how much there is, and how far the viewer is', async () => {
  openPage(() => HARBOUR);

  // Specials are episodes, but no season. A file with two episodes counts as two.
  expect(await screen.findByText('2021 to 2024, 3 seasons, 8 episodes')).toBeVisible();
  expect(screen.getByText('4 of 8 watched')).toBeVisible();
  expect(screen.getByRole('button', { name: 'Continue S2 E2' })).toBeVisible();
});

test.each([
  ['goes on', 2021, null, '2021, 1 season, 1 episode'],
  ['came and went in one year', 2021, 2021, '2021, 1 season, 1 episode'],
  ['has no year', null, null, '1 season, 1 episode'],
])('a series that %s has no end year', async (_, year, lastYear, says) => {
  openPage(() => series('Tide', year, [season(1, [1])], { lastYear }));

  expect(await screen.findByText(says)).toBeVisible();
});

test('it opens on the season of the next episode, with the specials last', async () => {
  openPage(() => HARBOUR);

  const seasons = await screen.findByRole('group', { name: 'Seasons' });
  const pills = within(seasons).getAllByRole('button');
  expect(pills.map((button) => button.textContent)).toEqual([
    'Season 1',
    'Season 2',
    'Season 3',
    'Specials',
  ]);
  expect(pill('Season 2')).toHaveAttribute('aria-pressed', 'true');
  expect(pill('Season 1')).toHaveAttribute('aria-pressed', 'false');

  const [first, next, last] = rows('Season 2');
  expect(first).toHaveTextContent('1Slack Water46 min');
  expect(next).toHaveTextContent('2Northern Line45 min, 17 min left');
  expect(next).toHaveAttribute('aria-current', 'true');
  expect(first).not.toHaveAttribute('aria-current');
  expect(last).toHaveTextContent('3Episode 3');
});

test('another season shows its own episodes, also two in one file', async () => {
  openPage(() => HARBOUR);
  const user = userEvent.setup();
  await screen.findByRole('region', { name: 'Season 2' });

  await user.click(pill('Season 1'));

  expect(pill('Season 1')).toHaveAttribute('aria-pressed', 'true');
  expect(screen.queryByRole('region', { name: 'Season 2' })).not.toBeInTheDocument();
  expect(rows('Season 1')[1]).toHaveTextContent('2–3Episodes 2–3');
});

test('a season that is only zips says to unzip it', async () => {
  openPage(() => HARBOUR);
  const user = userEvent.setup();
  await screen.findByRole('region', { name: 'Season 2' });

  await user.click(pill('Season 3'));

  expect(screen.getByRole('region', { name: 'Season 3' })).toHaveTextContent(
    'This season is in 2 zip files. Unzip them to watch it here.',
  );
});

test('a series with nothing but zips has nothing to play or to mark', async () => {
  openPage(() => series('Old Riders', 2008, [season(1, [], 1), season(2, [], 3)]));

  expect(await screen.findByText('2008, 2 seasons, still zipped')).toBeVisible();
  expect(screen.getByRole('region', { name: 'Season 1' })).toHaveTextContent(
    'This season is in a zip file. Unzip it to watch it here.',
  );
  expect(screen.queryByRole('button', { name: /^(Play|Continue|Mark)/ })).toBeNull();
  expect(screen.queryByText(/watched$/)).toBeNull();
});

test('a series that was never played starts with its first episode', async () => {
  openPage(() =>
    series('Tide', null, [season(0, [1]), season(1, [1, 2])], {
      next: { season: 1, episode: 1 },
    }),
  );

  expect(await screen.findByRole('button', { name: 'Play S1 E1' })).toBeVisible();
});

test('a series that is all watched can be played again from the start', async () => {
  const seen = [episode(1, { watch: WATCHED }), episode(2, { watch: WATCHED })];
  openPage(() =>
    series('Tide', null, [season(0, []), { number: 1, zips: 0, episodes: seen }]),
  );

  expect(await screen.findByRole('button', { name: 'Play S1 E1' })).toBeVisible();
  expect(screen.getByRole('button', { name: 'Mark as not watched' })).toBeVisible();
});

test('the whole series can be marked as watched, and the page shows it', async () => {
  let isMarked = false;
  const tide = () => {
    const watch = isMarked ? WATCHED : UNTOUCHED;
    return series('Tide', null, [
      { number: 0, zips: 0, episodes: [episode(1, { watch })] },
      { number: 1, zips: 0, episodes: [episode(1, { watch }), episode(2, { watch })] },
    ]);
  };
  const asked = openPage(tide, {
    set_watched: () => {
      isMarked = true;
    },
  });
  const user = userEvent.setup();

  await user.click(await screen.findByRole('button', { name: 'Mark as watched' }));

  expect(await screen.findByText('3 of 3 watched')).toBeVisible();
  const place = (season: number, episode: number) => ({
    title: tide().key,
    episode: { season, episode },
  });
  expect(asked).toContainEqual({
    command: 'set_watched',
    args: { videos: [place(1, 1), place(1, 2), place(0, 1)], watched: true },
  });
});

test('a mark that can not be saved says why', async () => {
  openPage(() => HARBOUR, {
    set_watched: () => {
      throw { kind: 'savedDataUnusable', details: 'the disk is full' };
    },
  });
  const user = userEvent.setup();

  await user.click(await screen.findByRole('button', { name: 'Mark as watched' }));

  expect(await screen.findByRole('alert')).toHaveTextContent(
    'Forgaya could not use its saved data: the disk is full.',
  );
  expect(screen.getByRole('button', { name: 'Mark as watched' })).toBeEnabled();
});

test('any episode can be played from its row', async () => {
  const asked = openPage(() => HARBOUR, { play_video: () => new Promise(() => {}) });
  const user = userEvent.setup();
  await screen.findByRole('region', { name: 'Season 2' });
  const last = within(screen.getByRole('group', { name: 'Episode 3' }));

  await user.click(last.getByRole('button', { name: 'Play' }));

  await waitFor(() =>
    expect(asked.find(({ command }) => command === 'play_video')?.args).toMatchObject({
      request: { video: { title: HARBOUR.key, episode: { season: 2, episode: 3 } } },
    }),
  );
  const started = within(screen.getByRole('group', { name: 'Northern Line' }));
  expect(started.getByRole('button', { name: 'Continue' })).toBeVisible();
});

test('the row of an episode says that it plays, also when its minutes are unknown', async () => {
  const vlc = madeUpVlc();
  openPage(() => HARBOUR, { play_video: vlc.play_video });
  const user = userEvent.setup();
  await screen.findByRole('region', { name: 'Season 2' });
  const last = within(screen.getByRole('group', { name: 'Episode 3' }));

  await user.click(last.getByRole('button', { name: 'Play' }));
  await act(async () => vlc.last().says({ kind: 'noLength' }));

  // Without the mouse on its row, a button is hidden. This one has news.
  const button = last.getByRole('button', { name: 'Playing in VLC' });
  expect(button.closest('.opacity-0')).toBeNull();
});

test('marking the last episode of a season by hand stays in that season', async () => {
  let watch = UNTOUCHED;
  const tide = () => {
    const seasons = [
      { number: 1, zips: 0, episodes: [episode(1, { watch })] },
      season(2, [1]),
    ];
    const next = { season: watch.watched ? 2 : 1, episode: 1 };
    return series('Tide', null, seasons, { next });
  };
  openPage(tide, {
    set_watched: (args) => {
      watch = (args as { watched: boolean }).watched ? WATCHED : UNTOUCHED;
    },
  });
  const user = userEvent.setup();
  await screen.findByRole('region', { name: 'Season 1' });
  const mark = screen.getByRole('button', { name: 'Episode 1' });

  await user.click(mark);

  expect(await screen.findByRole('button', { name: 'Continue S2 E1' })).toBeVisible();
  expect(screen.getByRole('region', { name: 'Season 1' })).toBeVisible();
  expect(mark).toHaveFocus();
});

test('when the last episode of a season is over, the page goes on with the next', async () => {
  let watch = UNTOUCHED;
  const vlc = madeUpVlc();
  const tide = () => {
    const seasons = [
      { number: 1, zips: 0, episodes: [episode(1, { watch })] },
      season(2, [1]),
    ];
    const next = { season: watch.watched ? 2 : 1, episode: 1 };
    return series('Tide', null, seasons, { next });
  };
  openPage(tide, { play_video: vlc.play_video });
  const user = userEvent.setup();

  await user.click(await screen.findByRole('button', { name: 'Play S1 E1' }));
  watch = WATCHED;
  await act(async () =>
    vlc.last().says({ kind: 'closed', isFinished: true, next: null }),
  );

  expect(await screen.findByRole('region', { name: 'Season 2' })).toBeVisible();
});

test('a series that has only specials says nothing about seasons', async () => {
  openPage(() => series('Tide', 2013, [season(0, [1, 2])]));

  expect(await screen.findByText('2013, 2 episodes')).toBeVisible();
});

test('the season that was chosen is still open after a look at the match', async () => {
  openPage(() => HARBOUR, { has_tmdb_key: () => false });
  const user = userEvent.setup();
  await screen.findByRole('region', { name: 'Season 2' });
  await user.click(pill('Season 1'));

  await user.click(screen.getByRole('link', { name: 'Wrong title?' }));
  await user.click(await screen.findByRole('link', { name: 'Back to Salt Harbour' }));

  expect(await screen.findByRole('region', { name: 'Season 1' })).toBeVisible();
});

test('a series that is gone after a scan leads back to the shelf', async () => {
  rustAnswers({
    library: () => madeUpLibrary({ series: [HARBOUR] }),
    check_library: () => NOTHING_NEW,
  });
  openApp('#/series/title/gone');

  expect(await screen.findByRole('link', { name: 'Salt Harbour 2021' })).toBeVisible();
});

test('the page follows a series whose folder turns out to be part of another', async () => {
  const folder = (name: string, number: number) =>
    series(name, null, [
      {
        number,
        zips: 0,
        episodes: [
          episode(1, { versions: [{ path: `${name}/S0${number}E01.mkv`, size: 1 }] }),
        ],
      },
    ]);
  const [first, second] = [folder('Tide', 1), folder('Tide Two', 2)];
  let shelf = [first, second];
  rustAnswers({
    library: () => madeUpLibrary({ series: shelf }),
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    match_titles: () => {
      shelf = [{ ...first, seasons: [...first.seasons, ...second.seasons] }];
      return { done: 2, total: 2 };
    },
  });
  openApp('#/series/title/tidetwo');

  expect(await screen.findByText('2 seasons, 2 episodes')).toBeVisible();
  expect(window.location.hash).toBe('#/series/title/tide');
});
