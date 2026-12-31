import { act, screen, waitFor, within } from '@testing-library/react';
import userEvent, { type UserEvent } from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { Series, Watch } from '@/shared/bridge/library';
import type { PlayRequest } from '@/shared/bridge/playing';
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
import { wordsOf } from '../setup/words';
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
const row = (episode: string) => screen.getByRole('button', { name: episode });
/** The text of the season that is open, and the drop-down list that changes it. */
const seasonButton = () => screen.getByRole('combobox', { name: 'Seasons' });
async function chooseSeason(user: UserEvent, name: RegExp) {
  await user.click(seasonButton());
  await user.click(screen.getByRole('option', { name }));
}

test('Series shows its posters as cards, which open the page of the series', async () => {
  rustAnswers({
    library: () => madeUpLibrary({ series: [HARBOUR, series('Tide', null, [])] }),
    check_library: () => NOTHING_NEW,
  });
  const user = userEvent.setup();
  openApp('#/series');

  const cards = await screen.findAllByRole('listitem');
  expect(cards.map(wordsOf)).toEqual(['Salt Harbour2021', 'Tide']);
  await user.click(screen.getByRole('link', { name: 'Salt Harbour 2021' }));

  expect(await screen.findByText('A ferry captain comes home.')).toBeVisible();
  expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent('Salt Harbour');
});

test('the page says how much there is, and how far the viewer is', async () => {
  openPage(() => HARBOUR);

  // Specials are episodes, but no season. A file with two episodes counts as two.
  expect(
    await screen.findByText('2021 to 2024, 3 seasons, 4 of 8 watched'),
  ).toBeVisible();
  expect(screen.getByRole('button', { name: 'Continue S2 E2' })).toBeVisible();
});

test.each([
  ['goes on', 2021, null, '2021, 1 season, 0 of 1 watched'],
  ['came and went in one year', 2021, 2021, '2021, 1 season, 0 of 1 watched'],
  ['has no year', null, null, '1 season, 0 of 1 watched'],
])('a series that %s has no end year', async (_, year, lastYear, says) => {
  openPage(() => series('Tide', year, [season(1, [1])], { lastYear }));

  expect(await screen.findByText(says)).toBeVisible();
});

test('it opens on the season of the next episode', async () => {
  openPage(() => HARBOUR);

  await screen.findByRole('region', { name: 'Season 2' });
  expect(seasonButton()).toHaveTextContent('Season 2');

  const [first, next, last] = rows('Season 2');
  expect(first).toHaveTextContent('1. Slack Water46 min');
  expect(next).toHaveTextContent('2. Northern Line45 min, 17 min left');
  expect(next).toHaveAttribute('aria-current', 'true');
  expect(first).not.toHaveAttribute('aria-current');
  expect(last).toHaveTextContent(/^Episode 3/);
});

test('another season shows its own episodes, also two in one file', async () => {
  openPage(() => HARBOUR);
  const user = userEvent.setup();
  await screen.findByRole('region', { name: 'Season 2' });

  await chooseSeason(user, /^Season 1/);

  expect(seasonButton()).toHaveTextContent('Season 1');
  expect(screen.queryByRole('region', { name: 'Season 2' })).not.toBeInTheDocument();
  expect(rows('Season 1')[1]).toHaveTextContent(/^Episodes 2–3/);
});

test('a season that is only zips says to unzip it', async () => {
  openPage(() => HARBOUR);
  const user = userEvent.setup();
  await screen.findByRole('region', { name: 'Season 2' });

  await chooseSeason(user, /^Season 3/);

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

test('the row to go on with changes when the mouse leaves, so no circle moves away from it', async () => {
  let last = 2;
  const show = () =>
    series(
      'Lamp Street',
      2020,
      [
        {
          number: 1,
          zips: 0,
          episodes: [1, 2, 3, 4].map((number) =>
            episode(number, { watch: number < last ? WATCHED : UNTOUCHED }),
          ),
        },
      ],
      { next: { season: 1, episode: last } },
    );
  openPage(show, {
    set_watched: () => {
      last += 1;
    },
  });
  const user = userEvent.setup();
  await screen.findByRole('region', { name: 'Season 1' });
  const next = () =>
    rows('Season 1').findIndex((one) => one.hasAttribute('aria-current')) + 1;
  const circle = (number: number) =>
    within(rows('Season 1')[number - 1] as HTMLElement).getByRole('button', {
      pressed: number < last,
    });
  expect(next()).toBe(2);

  await user.click(circle(2));
  await screen.findByText(/2 of 4 watched/);
  expect(next()).toBe(2);

  await user.hover(screen.getByRole('heading', { level: 1 }));
  expect(next()).toBe(3);
});

test('a circle that the keyboard presses brings the row to go on with at once', async () => {
  let isMarked = false;
  const show = () =>
    series(
      'Lamp Street',
      2020,
      [
        {
          number: 1,
          zips: 0,
          episodes: [episode(1, { watch: isMarked ? WATCHED : UNTOUCHED }), episode(2)],
        },
      ],
      { next: { season: 1, episode: isMarked ? 2 : 1 } },
    );
  openPage(show, {
    set_watched: () => {
      isMarked = true;
    },
  });
  const user = userEvent.setup();
  await screen.findByRole('region', { name: 'Season 1' });
  const [first] = rows('Season 1');
  within(first as HTMLElement)
    .getByRole('button', { pressed: false })
    .focus();

  await user.keyboard('{Enter}');

  await waitFor(() =>
    expect(rows('Season 1')[1]).toHaveAttribute('aria-current', 'true'),
  );
});

test('a series that is all watched can be played again from the start', async () => {
  const seen = [episode(1, { watch: WATCHED }), episode(2, { watch: WATCHED })];
  openPage(() =>
    series('Tide', null, [season(0, []), { number: 1, zips: 0, episodes: seen }]),
  );

  expect(await screen.findByRole('button', { name: 'Play S1 E1' })).toBeVisible();
  expect(screen.getByRole('button', { name: 'Mark as not watched' })).toBeVisible();
});

test('marking the whole series asks first, and Cancel leaves it as it is', async () => {
  const asked = openPage(() => HARBOUR);
  const user = userEvent.setup();
  const mark = await screen.findByRole('button', { name: 'Mark as watched' });

  await user.click(mark);
  const question = screen.getByRole('dialog', {
    name: 'Mark the whole series as watched?',
  });
  expect(question).toHaveTextContent('These are 8 episodes.');
  await user.click(within(question).getByRole('button', { name: 'Cancel' }));

  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(mark).toHaveFocus();
  expect(asked.map(({ command }) => command)).not.toContain('set_watched');
});

test('taking all marks of a series away asks first too', async () => {
  const seen = [episode(1, { watch: WATCHED }), episode(2, { watch: WATCHED })];
  const asked = openPage(
    () => series('Tide', null, [{ number: 1, zips: 0, episodes: seen }]),
    { set_watched: () => undefined },
  );
  const user = userEvent.setup();

  await user.click(await screen.findByRole('button', { name: 'Mark as not watched' }));
  const question = screen.getByRole('dialog', {
    name: 'Mark the whole series as not watched?',
  });
  expect(asked.map(({ command }) => command)).not.toContain('set_watched');
  const takeAway = within(question).getByRole('button', { name: 'Mark as not watched' });
  expect(takeAway).toHaveClass('border-danger');
  await user.click(takeAway);

  expect(asked.map(({ command }) => command)).toContain('set_watched');
  await act(async () => {});
});

test('a series with one episode is marked without a question', async () => {
  const asked = openPage(() => series('Tide', null, [season(1, [1])]), {
    set_watched: () => undefined,
  });
  const user = userEvent.setup();

  await user.click(await screen.findByRole('button', { name: 'Mark as watched' }));

  expect(asked.map(({ command }) => command)).toContain('set_watched');
  await act(async () => {});
});

/** Presses the button of the series, and says yes to the question. */
async function markAll(user: UserEvent) {
  await user.click(await screen.findByRole('button', { name: 'Mark as watched' }));
  const question = within(screen.getByRole('dialog'));
  await user.click(question.getByRole('button', { name: 'Mark as watched' }));
}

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

  await markAll(user);

  expect(await screen.findByText(/, 3 of 3 watched$/)).toBeVisible();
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

  await markAll(user);

  expect(await screen.findByRole('alert')).toHaveTextContent(
    'Forgaya could not use its saved data: the disk is full.',
  );
  expect(screen.getByRole('button', { name: 'Mark as watched' })).toBeEnabled();
});

const playedIn = (asked: ReturnType<typeof openPage>) =>
  asked
    .filter(({ command }) => command === 'play_video')
    .map(({ args }) => (args as { request: PlayRequest }).request);

test('the whole row of an episode is one button that plays it', async () => {
  const asked = openPage(() => HARBOUR, { play_video: () => new Promise(() => {}) });
  const user = userEvent.setup();
  await screen.findByRole('region', { name: 'Season 2' });

  await user.click(row('Play S2 E3, Episode 3'));

  await waitFor(() => expect(playedIn(asked)).toHaveLength(1));
  expect(playedIn(asked)[0]).toMatchObject({
    video: { title: HARBOUR.key, episode: { season: 2, episode: 3 } },
    fromStart: false,
  });
});

test('a started episode goes on, and one that was watched starts anew', async () => {
  openPage(() => HARBOUR);

  await screen.findByRole('region', { name: 'Season 2' });
  // The length and how much is left are read with it.
  expect(row('Continue S2 E2, Northern Line')).toHaveAccessibleDescription(
    '45 min, 17 min left',
  );
  expect(row('Play S2 E1, Slack Water')).toHaveAccessibleDescription('46 min');
});

test('only a started episode can be played from the beginning', async () => {
  const asked = openPage(() => HARBOUR, { play_video: () => new Promise(() => {}) });
  const user = userEvent.setup();
  await screen.findByRole('region', { name: 'Season 2' });
  const [first, started, last] = rows('Season 2').map((one) => within(one));
  const name = 'Play from the beginning';
  expect(first?.queryByRole('button', { name })).toBeNull();
  expect(last?.queryByRole('button', { name })).toBeNull();

  const fromStart = started?.getByRole('button', { name }) as HTMLElement;
  expect(fromStart).toHaveAccessibleDescription('Northern Line');
  await user.click(fromStart);

  await waitFor(() => expect(playedIn(asked)).toHaveLength(1));
  expect(playedIn(asked)[0]).toMatchObject({
    video: { episode: { season: 2, episode: 2 } },
    fromStart: true,
  });
  // What was pressed is gone, so the keyboard is on the row.
  expect(fromStart).not.toBeInTheDocument();
  expect(row('Playing in VLC: S2 E2, Northern Line')).toHaveFocus();
});

test('the circle marks an episode and does not play it', async () => {
  const asked = openPage(() => HARBOUR, { set_watched: () => null });
  const user = userEvent.setup();
  await screen.findByRole('region', { name: 'Season 2' });

  await user.click(screen.getByRole('button', { name: 'Slack Water' }));

  await waitFor(() =>
    expect(asked.map(({ command }) => command)).toContain('set_watched'),
  );
  expect(playedIn(asked)).toEqual([]);
});

test('the row of an episode says that it plays, and then pressing it does nothing', async () => {
  const vlc = madeUpVlc();
  openPage(() => HARBOUR, { play_video: vlc.play_video });
  const user = userEvent.setup();
  await screen.findByRole('region', { name: 'Season 2' });

  await user.click(row('Play S2 E3, Episode 3'));
  await act(async () => vlc.last().says({ kind: 'noLength' }));

  const open = row('Playing in VLC: S2 E3, Episode 3');
  expect(open).toHaveAttribute('aria-disabled', 'true');
  const last = rows('Season 2')[2] as HTMLElement;
  expect(within(last).getByText('Playing in VLC')).toBeVisible();
  await user.click(open);
  await user.keyboard('{Enter}');
  expect(vlc.plays).toHaveLength(1);

  await act(async () =>
    vlc.last().says({ kind: 'closed', isFinished: false, next: null }),
  );
  expect(row('Play S2 E3, Episode 3')).toHaveFocus();
  expect(within(last).queryByText('Playing in VLC')).toBeNull();
});

test('an episode with two copies asks which one, and the keyboard comes back', async () => {
  const vlc = madeUpVlc();
  const copies = ['Tide 720p.mkv', 'Tide 1080p.mkv'].map((path) => ({ path, size: 9e8 }));
  const episodes = [episode(1, { versions: copies })];
  openPage(() => series('Tide', null, [{ number: 1, zips: 0, episodes }]), {
    play_video: vlc.play_video,
  });
  const user = userEvent.setup();
  const play = await screen.findByRole('button', { name: 'Play S1 E1, Episode 1' });

  await user.click(play);
  expect(vlc.plays).toHaveLength(0);
  await user.click(screen.getByRole('button', { name: /^1080p/ }));

  expect(vlc.last().request).toMatchObject({ version: 'Tide 1080p.mkv' });
  expect(play).toHaveFocus();
});

const TOLD = [
  { season: 2, episode: 1, overview: 'The tide stands still, and so does she.' },
  { season: 2, episode: 3, overview: 'Two bells ring at once.' },
  { season: 1, episode: 1, overview: 'She comes home.' },
];

test('what happens in an episode is under its name', async () => {
  const asked = openPage(() => HARBOUR, { episode_overviews: () => TOLD });

  const words = await screen.findByText('The tide stands still, and so does she.');
  expect(asked).toContainEqual({
    command: 'episode_overviews',
    args: { series: HARBOUR.key },
  });
  const [first, second, third] = rows('Season 2');
  expect(first).toContainElement(words);
  // It finds its own direction, as every name does.
  expect(words).toHaveAttribute('dir', 'auto');
  expect(row('Play S2 E1, Slack Water')).toHaveAccessibleDescription(
    '46 min The tide stands still, and so does she.',
  );
  expect(second).toHaveTextContent(/^2\. Northern Line45 min, 17 min left/);
  expect(third).toHaveTextContent('Episode 3Two bells ring at once.');
});

test('the page does not wait for what happens in the episodes', async () => {
  let tell = (_: typeof TOLD) => {};
  openPage(() => HARBOUR, {
    episode_overviews: () =>
      new Promise<typeof TOLD>((resolve) => {
        tell = resolve;
      }),
  });

  await screen.findByRole('region', { name: 'Season 2' });
  expect(rows('Season 2')).toHaveLength(3);
  const before = rows('Season 2')[0];
  await act(async () => tell(TOLD));

  // The same row gets its words. It is not drawn anew.
  expect(rows('Season 2')[0]).toBe(before);
  expect(before).toHaveTextContent('The tide stands still');
});

test('without the descriptions the episodes are all there', async () => {
  openPage(() => HARBOUR, {
    episode_overviews: () => {
      throw { kind: 'savedDataUnusable', details: 'the disk is full' };
    },
  });

  await screen.findByRole('region', { name: 'Season 2' });
  expect(rows('Season 2')).toHaveLength(3);
});

test('descriptions that are found while the page is open show too', async () => {
  let isFound = false;
  // Rust gives a new library each time, also when it says the same.
  openPage(() => ({ ...HARBOUR }), {
    has_tmdb_key: () => true,
    match_titles: () => {
      isFound = true;
      return { done: 1, total: 1 };
    },
    episode_overviews: () => (isFound ? TOLD : []),
  });

  expect(await screen.findByText('Two bells ring at once.')).toBeVisible();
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

  expect(await screen.findByText('2013, 0 of 2 watched')).toBeVisible();
});

test('the season that was chosen is still open after a look at the match', async () => {
  openPage(() => HARBOUR, { has_tmdb_key: () => false });
  const user = userEvent.setup();
  await screen.findByRole('region', { name: 'Season 2' });
  await chooseSeason(user, /^Season 1/);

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

  expect(await screen.findByText('2 seasons, 0 of 2 watched')).toBeVisible();
  expect(window.location.hash).toBe('#/series/title/tide');
});
