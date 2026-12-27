import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { Library } from '@/shared/bridge/library';
import { madeUpLibrary, movie, NOTHING_NEW, rustAnswers, season } from '../setup/rust';
import { openApp } from './openApp';

const LANTERN = [movie('Lantern', 2001, 'Lantern'), movie('Lantern II', 2004, 'Lantern')];

function openWith(parts: Partial<Library>, address = '') {
  const library = madeUpLibrary(parts);
  const asked = rustAnswers({
    library: () => library,
    check_library: () => NOTHING_NEW,
  });
  openApp(address);
  return asked;
}

test('the saved library shows at once, and new files join it after the check', async () => {
  const saved = madeUpLibrary({ movies: [movie('Paper Boats', 2011)] });
  const newer = madeUpLibrary({
    movies: [movie('Copper Tide', 1999), movie('Paper Boats', 2011)],
  });
  let isChecked = false;
  let finishCheck = () => {};
  rustAnswers({
    library: () => (isChecked ? newer : saved),
    check_library: () =>
      new Promise((resolve) => {
        finishCheck = () => {
          isChecked = true;
          resolve({ ...NOTHING_NEW, added: 1 });
        };
      }),
  });

  openApp('#/movies');

  expect(await screen.findByText('Paper Boats')).toBeVisible();
  expect(screen.queryByText('Copper Tide')).not.toBeInTheDocument();
  finishCheck();
  expect(await screen.findByText('Copper Tide')).toBeVisible();
});

test('a check that finds nothing new does not load the library again', async () => {
  const asked = openWith({ movies: [movie('Paper Boats', 2011)] }, '#/settings');

  await screen.findByText(/^Nothing new/);

  expect(asked.filter(({ command }) => command === 'library')).toHaveLength(1);
});

test('a movie shows its title and its year', async () => {
  openWith({ movies: [movie('Paper Boats', 2011), movie('Old Reel', null)] }, '#/movies');

  const cards = await screen.findAllByRole('listitem');

  expect(cards.map((card) => card.textContent)).toEqual(['Paper Boats2011', 'Old Reel']);
});

test('a set of movies is one card, which opens to show its movies, oldest first', async () => {
  openWith({ movies: [movie('Copper Tide', 1999), ...LANTERN.toReversed()] }, '#/movies');
  const user = userEvent.setup();

  const set = await screen.findByRole('link', { name: 'Lantern 2 movies' });
  expect(screen.getAllByRole('listitem')).toHaveLength(2);
  await user.click(set);

  expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent('Lantern');
  const cards = screen.getAllByRole('listitem');
  expect(cards.map((card) => card.textContent)).toEqual([
    'Lantern2001',
    'Lantern II2004',
  ]);

  await user.click(screen.getByRole('link', { name: 'All movies' }));
  expect(await screen.findByText('Copper Tide')).toBeVisible();
});

test('a set with signs in its name can be opened', async () => {
  const name = '50% / Half & Half?';
  openWith(
    { movies: [movie('Half', 2001, name), movie('Half 2', 2002, name)] },
    '#/movies',
  );
  const user = userEvent.setup();

  await user.click(await screen.findByRole('link', { name: `${name} 2 movies` }));

  expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent(name);
  expect(screen.getAllByRole('listitem')).toHaveLength(2);
});

test('a series opens to show its seasons and episodes', async () => {
  openWith(
    {
      series: [
        {
          title: 'Tide',
          year: 2013,
          seasons: [
            season(0, [1]),
            season(1, [1, 2, 3]),
            { number: 2, episodes: [{ first: 1, last: 2 }], zips: 0 },
          ],
        },
      ],
    },
    '#/series',
  );
  const user = userEvent.setup();

  const tide = await screen.findByRole('button', { name: /^Tide/ });
  expect(tide).toHaveTextContent('Tide20133 seasons, 5 episodes');
  expect(tide).toHaveAttribute('aria-expanded', 'false');
  expect(screen.queryByText('Season 1')).not.toBeInTheDocument();

  await user.click(tide);

  expect(tide).toHaveAttribute('aria-expanded', 'true');
  const seasons = screen.getAllByRole('region').map((region) => region.textContent);
  expect(seasons).toEqual(['Specials1', 'Season 1123', 'Season 21–2']);
});

test('a season that is only zips says to unzip it', async () => {
  openWith(
    {
      series: [
        {
          title: 'Old Riders',
          year: 2008,
          seasons: [season(1, [], 1), season(2, [], 3)],
        },
      ],
    },
    '#/series',
  );
  const user = userEvent.setup();

  const riders = await screen.findByRole('button', { name: /^Old Riders/ });
  expect(riders).toHaveTextContent('2 seasons, still zipped');
  await user.click(riders);

  const first = screen.getByRole('region', { name: 'Season 1' });
  expect(first).toHaveTextContent(
    'This season is in a zip file. Unzip it to watch it here.',
  );
  const second = screen.getByRole('region', { name: 'Season 2' });
  expect(second).toHaveTextContent(
    'This season is in 3 zip files. Unzip them to watch it here.',
  );
});

test('Home says what is in the library', async () => {
  openWith({
    movies: LANTERN,
    series: [{ title: 'Tide', year: null, seasons: [season(1, [1, 2])] }],
  });

  expect(await screen.findByText('2 movies and 1 series')).toBeVisible();
});

test('an unplugged drive is said on every page, and the library stays', async () => {
  rustAnswers({
    library: () => madeUpLibrary({ movies: [movie('Paper Boats', 2011)] }),
    check_library: () => {
      throw { kind: 'folderMissing', path: 'D:\\Media\\Films' };
    },
  });
  openApp('#/movies');

  expect(await screen.findByRole('alert')).toHaveTextContent(
    'D:\\Media\\Films is not there.',
  );
  expect(screen.getByText('Paper Boats')).toBeVisible();
});

test('Settings shows the folders and can scan them again', async () => {
  let checks = 0;
  rustAnswers({
    library: () => madeUpLibrary(),
    check_library: () => {
      checks += 1;
      return checks === 1
        ? NOTHING_NEW
        : { ...NOTHING_NEW, added: 2, changed: 1, removed: 1, milliseconds: 1340 };
    },
  });
  const user = userEvent.setup();
  openApp('#/settings');

  const folders = await screen.findByRole('region', { name: 'Your folders' });
  expect(folders).toHaveTextContent('D:\\Media');
  expect(folders).toHaveTextContent('Films');
  expect(folders).toHaveTextContent('Shows');
  expect(
    await screen.findByText('Nothing new. The scan took 0.12 seconds.'),
  ).toBeVisible();

  await user.click(screen.getByRole('button', { name: 'Scan again' }));

  expect(
    await screen.findByText(
      '2 files added, 1 changed, 1 removed. The scan took 1.34 seconds.',
    ),
  ).toBeVisible();
  expect(screen.getByRole('link', { name: 'Change folders' })).toBeVisible();
});

test('a scan too short to measure does not read as no time at all', async () => {
  rustAnswers({
    library: () => madeUpLibrary(),
    check_library: () => ({ ...NOTHING_NEW, milliseconds: 3 }),
  });
  openApp('#/settings');

  expect(
    await screen.findByText('Nothing new. The scan took 0.01 seconds.'),
  ).toBeVisible();
});

test('a scan that is running can not be started twice', async () => {
  const asked = rustAnswers({
    library: () => madeUpLibrary(),
    check_library: () => new Promise(() => {}),
  });
  openApp('#/settings');

  const button = await screen.findByRole('button', { name: 'Scanning…' });

  expect(button).toBeDisabled();
  await waitFor(() =>
    expect(asked.filter(({ command }) => command === 'check_library')).toHaveLength(1),
  );
});

test('Settings lists the files that no rule could place, and why', async () => {
  openWith(
    {
      unclear: [
        { path: 'Tide/finale.mkv', reason: 'noEpisode' },
        { path: 'disc/VIDEO_TS/VTS_01_1.VOB', reason: 'disc' },
      ],
    },
    '#/settings',
  );

  const list = await screen.findByRole('region', { name: '2 files need your help' });

  const rows = within(list).getAllByRole('listitem');
  expect(rows[0]).toHaveTextContent('Tide/finale.mkv');
  expect(rows[0]).toHaveTextContent('Its name has no episode number.');
  expect(rows[1]).toHaveTextContent(
    'This is a copy of a disc, which Forgaya can’t show yet.',
  );
});

test('Settings names the folders that could not be read', async () => {
  rustAnswers({
    library: () => madeUpLibrary(),
    check_library: () => ({ ...NOTHING_NEW, unreadable: ['D:\\Media\\Films\\Locked'] }),
  });
  openApp('#/settings');

  const list = await screen.findByRole('region', { name: '1 place could not be read' });
  expect(list).toHaveTextContent('D:\\Media\\Films\\Locked');
});
