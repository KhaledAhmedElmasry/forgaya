import { act, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { Library, Watch } from '@/shared/bridge/library';
import { resizePageTo } from '../setup/room';
import {
  episode,
  madeUpLibrary,
  movie,
  NOTHING_NEW,
  rustAnswers,
  season,
  series,
  set,
  UNTOUCHED,
} from '../setup/rust';
import { madeUpVlc } from '../setup/vlc';
import { openApp } from './openApp';

const picture = (name: string) => `C:\\data\\posters\\${name}.jpg`;
const addressOf = (name: string) =>
  `http://asset.localhost/${encodeURIComponent(picture(name))}`;

const stoppedAt = (seconds: number, length: number, changedAt: number): Watch => ({
  ...UNTOUCHED,
  position: { seconds, length },
  changedAt,
});

const HARBOUR = series(
  'Salt Harbour',
  2021,
  [
    {
      number: 2,
      zips: 0,
      episodes: [
        episode(3, { watch: { ...UNTOUCHED, watched: true, changedAt: 100 } }),
        episode(4, { watch: stoppedAt(1660, 2700, 900), still: picture('still') }),
      ],
    },
  ],
  {
    next: { season: 2, episode: 4 },
    backdrop: picture('harbour'),
    poster: picture('harbour-poster'),
  },
);
const FERRY = movie('The Long Ferry', 2019, {
  watch: stoppedAt(600, 3480, 500),
  backdrop: picture('ferry'),
});

function openHome(parts: Partial<Library>) {
  const vlc = madeUpVlc();
  const asked = rustAnswers({
    library: () => madeUpLibrary(parts),
    check_library: () => NOTHING_NEW,
    play_video: vlc.play_video,
    // It never answers, so what shows is what the page knows by itself.
    put_away: () => new Promise(() => {}),
  });
  openApp();
  return { asked, vlc };
}

const row = (name: string) => screen.findByRole('region', { name });
const links = (part: HTMLElement) =>
  within(part)
    .queryAllByRole('listitem')
    .map((card) => within(card).getByRole('link').getAttribute('aria-label'));

test('the banner goes on with what was played last', async () => {
  const { asked } = openHome({ movies: [{ movie: FERRY }], series: [HARBOUR] });
  const user = userEvent.setup();

  expect(
    await screen.findByRole('heading', { level: 1, name: 'Salt Harbour' }),
  ).toBeVisible();
  expect(screen.getByText('Season 2, episode 4. You stopped at 27:40.')).toBeVisible();
  const banner = screen.getByRole('region', { name: 'Salt Harbour' });
  // In its card, the next one beside it, and once more, very soft, behind the window.
  const pictures = [...document.querySelectorAll('[data-picture] img')];
  expect(pictures.map((image) => image.getAttribute('src'))).toEqual([
    addressOf('harbour'),
    addressOf('harbour'),
    addressOf('ferry'),
  ]);

  await user.click(within(banner).getByRole('button', { name: 'Continue' }));
  await waitFor(() =>
    expect(asked.find(({ command }) => command === 'play_video')?.args).toMatchObject({
      request: { video: { title: HARBOUR.key, episode: { season: 2, episode: 4 } } },
    }),
  );
  await user.click(within(banner).getByRole('link', { name: 'Episodes' }));
  expect(await screen.findByRole('region', { name: 'Season 2' })).toBeVisible();
});

test('beside the banner is the next one that was started, and a press brings it', async () => {
  const { asked } = openHome({ movies: [{ movie: FERRY }], series: [HARBOUR] });
  const user = userEvent.setup();

  await user.click(await screen.findByRole('button', { name: 'Next: The Long Ferry' }));

  const banner = screen.getByRole('region', { name: 'The Long Ferry' });
  expect(banner).toHaveTextContent('You stopped at 10:00.');
  await user.click(within(banner).getByRole('button', { name: 'Continue' }));
  await waitFor(() =>
    expect(asked.find(({ command }) => command === 'play_video')?.args).toMatchObject({
      request: { video: { title: FERRY.key } },
    }),
  );
});

test('the way back from a title leads to the banner that was there', async () => {
  openHome({ movies: [{ movie: FERRY }], series: [HARBOUR] });
  const user = userEvent.setup();
  await user.click(await screen.findByRole('button', { name: 'Next: The Long Ferry' }));

  await user.click(screen.getByRole('link', { name: 'Details' }));
  await screen.findByRole('link', { name: 'All movies' });
  window.history.back();

  expect(
    await screen.findByRole('heading', { level: 1, name: 'The Long Ferry' }),
  ).toBeVisible();
});

test('with one started title there is nothing beside the banner', async () => {
  openHome({ movies: [{ movie: FERRY }] });

  await screen.findByRole('heading', { level: 1, name: 'The Long Ferry' });
  expect(screen.queryByRole('button', { name: /^(Next|Before): / })).toBeNull();
});

test('the banner of a movie says where it stopped, and leads to its details', async () => {
  openHome({ movies: [{ movie: { ...FERRY, watch: stoppedAt(3725, 7440, 5) } }] });
  const user = userEvent.setup();

  expect(await screen.findByText('You stopped at 1:02:05.')).toBeVisible();
  await user.click(screen.getByRole('link', { name: 'Details' }));

  expect(await screen.findByText(/, 1 h 2 left$/)).toBeVisible();
});

test('while VLC has it open, the banner does not say that it stopped', async () => {
  const { vlc } = openHome({ movies: [{ movie: FERRY }], series: [HARBOUR] });
  const user = userEvent.setup();
  const banner = await screen.findByRole('region', { name: 'Salt Harbour' });

  await user.click(within(banner).getByRole('button', { name: 'Continue' }));
  expect(banner).toHaveTextContent('Season 2, episode 4. Playing now.');
  await act(async () =>
    vlc.last().says({ kind: 'at', position: { seconds: 1800, length: 2700 } }),
  );
  expect(banner).toHaveTextContent('Season 2, episode 4. Playing now.');

  await act(async () =>
    vlc.last().says({ kind: 'closed', isFinished: false, next: null }),
  );
  await waitFor(() => expect(banner).toHaveTextContent('You stopped at'));
});

test('a movie that VLC has open is playing now', async () => {
  openHome({ movies: [{ movie: FERRY }] });
  const user = userEvent.setup();

  await user.click(await screen.findByRole('button', { name: 'Continue' }));

  expect(screen.getByRole('region', { name: 'The Long Ferry' })).toHaveTextContent(
    'Playing now.',
  );
});

test('all the started titles are still open after a look at one', async () => {
  const movies = Array.from({ length: 7 }, (_, index) => ({
    movie: movie(`Reel ${index}`, null, { watch: stoppedAt(60, 6000, 100 - index) }),
  }));
  openHome({ movies });
  const user = userEvent.setup();
  await user.click(await screen.findByRole('button', { name: 'Show all 7' }));

  await user.click(
    within(await row('Continue watching')).getByRole('link', { name: /^Reel 6/ }),
  );
  await screen.findByRole('link', { name: 'All movies' });
  window.history.back();

  expect(await screen.findByRole('button', { name: 'Show fewer' })).toBeVisible();
});

test('nothing is said about started titles before the library is there', async () => {
  rustAnswers({ library: () => new Promise(() => {}) });
  openApp();

  expect(await screen.findByRole('main')).toBeVisible();
  expect(screen.queryByText(/^Titles you start/)).not.toBeInTheDocument();
});

test('an episode that comes next, and was not started, is named as the next', async () => {
  const seen: Watch = { ...UNTOUCHED, watched: true, changedAt: 100 };
  openHome({
    series: [
      series(
        'Tide',
        null,
        [
          {
            number: 1,
            zips: 0,
            episodes: [episode(1, { watch: seen }), episode(2, { last: 3 })],
          },
        ],
        { next: { season: 1, episode: 2 } },
      ),
    ],
  });

  expect(
    await screen.findByText('Season 1, episodes 2–3. Not started yet.'),
  ).toBeVisible();
});

test('Continue watching shows how far each title is, what was played last first', async () => {
  openHome({ movies: [{ movie: FERRY }], series: [HARBOUR] });

  const started = await row('Continue watching');

  const cards = within(started).getAllByRole('listitem');
  expect(cards.map((card) => card.textContent)).toEqual([
    'Salt HarbourS2 E4',
    'The Long Ferry48 min left',
  ]);
  expect(links(started)).toEqual(['Salt Harbour S2 E4', 'The Long Ferry 48 min left']);
  // The picture of the episode, else the wide one of the title, else its poster.
  expect(cards.map((card) => card.querySelector('img')?.src)).toEqual([
    addressOf('still'),
    addressOf('ferry'),
  ]);
});

test('a title can be taken out of Continue watching, and the keyboard goes to the next', async () => {
  const { asked } = openHome({ movies: [{ movie: FERRY }], series: [HARBOUR] });
  const user = userEvent.setup();
  const started = await row('Continue watching');
  const takeOut = (name: string) =>
    within(started).getByRole('button', {
      name: `Remove ${name} from Continue watching`,
    });

  await user.click(takeOut('Salt Harbour'));

  expect(links(started)).toEqual(['The Long Ferry 48 min left']);
  expect(within(started).getByRole('link')).toHaveFocus();
  // The large banner goes on with what is left.
  expect(screen.getByRole('heading', { level: 1 })).toHaveTextContent('The Long Ferry');
  expect(asked).toContainEqual({
    command: 'put_away',
    args: { title: HARBOUR.key },
  });

  takeOut('The Long Ferry').focus();
  await user.keyboard('{Enter}');
  expect(started).toHaveTextContent('Titles you start will wait here');
  expect(
    within(started).getByRole('heading', { name: 'Continue watching' }),
  ).toHaveFocus();
});

test('what plays now can not be taken out of Continue watching', async () => {
  const { vlc } = openHome({ movies: [{ movie: FERRY }], series: [HARBOUR] });
  const user = userEvent.setup();
  const started = await row('Continue watching');
  const takeOut = () => within(started).getAllByRole('button', { name: /^Remove/ });
  expect(takeOut()).toHaveLength(2);

  await user.click(screen.getByRole('button', { name: 'Continue' }));
  act(() => vlc.last().opens());

  expect(takeOut()).toHaveLength(1);
  await act(async () => {});
});

test('a started title goes on right from its card', async () => {
  const { asked, vlc } = openHome({ movies: [{ movie: FERRY }], series: [HARBOUR] });
  const user = userEvent.setup();
  const started = await row('Continue watching');

  await user.click(
    within(started).getByRole('button', { name: 'Continue The Long Ferry' }),
  );

  expect(asked).toContainEqual({
    command: 'play_video',
    args: expect.objectContaining({
      request: expect.objectContaining({ video: { title: FERRY.key, episode: null } }),
    }),
  });
  act(() => vlc.last().opens());
  expect(
    within(started).queryByRole('button', { name: 'Continue The Long Ferry' }),
  ).toBeNull();
  await act(async () => {});
});

test('without a wide picture, the poster stands in Continue watching', async () => {
  openHome({
    movies: [{ movie: { ...FERRY, backdrop: null, poster: picture('poster') } }],
  });

  const started = await row('Continue watching');

  expect(started.querySelector('img')?.src).toBe(addressOf('poster'));
});

test('more started titles than fit wait behind a button', async () => {
  const movies = Array.from({ length: 7 }, (_, index) => ({
    movie: movie(`Reel ${index}`, null, { watch: stoppedAt(60, 6000, 100 - index) }),
  }));
  openHome({ movies });
  const user = userEvent.setup();
  const started = await row('Continue watching');
  expect(links(started)).toHaveLength(4);

  await user.click(within(started).getByRole('button', { name: 'Show all 7' }));
  expect(links(started)).toHaveLength(7);
  await user.click(within(started).getByRole('button', { name: 'Show fewer' }));

  expect(links(started)).toHaveLength(4);
});

test('Movies and Series show the newest files first, and lead to the rest', async () => {
  openHome({
    movies: [
      { movie: movie('Copper Tide', 1999, { addedAt: 200 }) },
      set('Lantern', [
        movie('Lantern', 2001, { addedAt: 100 }),
        movie('Lantern II', 2004, { addedAt: 900 }),
      ]),
      { movie: movie('Paper Boats', 2011, { addedAt: 500 }) },
    ],
    series: [
      series('Old Riders', 2008, [season(1, [1])], { addedAt: 100 }),
      series('Tide', 2013, [season(1, [1])], { addedAt: 300 }),
    ],
  });
  const user = userEvent.setup();

  expect(links(await row('Movies'))).toEqual([
    'Lantern 2 movies',
    'Paper Boats 2011',
    'Copper Tide 1999',
  ]);
  expect(links(await row('Series'))).toEqual(['Tide 2013', 'Old Riders 2008']);

  await user.click(screen.getByRole('link', { name: 'All movies' }));
  expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent('Movies');
});

test('a row holds as many cards as the window has room for', async () => {
  const movies = Array.from({ length: 30 }, (_, index) => ({
    movie: movie(`Reel ${index}`, null),
  }));
  openHome({ movies });
  const shelf = await row('Movies');
  expect(links(shelf)).toHaveLength(6);

  resizePageTo(670);
  expect(links(shelf)).toHaveLength(3);
  resizePageTo(1630);
  expect(links(shelf)).toHaveLength(8);
});

test('until something is started, Home says that the library is ready', async () => {
  openHome({ movies: [{ movie: movie('Paper Boats', 2011) }] });

  expect(
    await screen.findByRole('heading', { level: 1, name: 'Your library is ready' }),
  ).toBeVisible();
  expect(await row('Continue watching')).toHaveTextContent(
    'Titles you start will wait here at the minute you stopped.',
  );
  expect(screen.queryByRole('region', { name: 'Series' })).not.toBeInTheDocument();
});
