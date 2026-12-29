import { screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import { noticeMark } from '../setup/noticeMark';
import { madeUpLibrary, movie, NOTHING_NEW, rustAnswers } from '../setup/rust';
import { openApp } from './openApp';

const movies = () => screen.getByRole('group', { name: 'Which folder has your movies?' });
const series = () => screen.getByRole('group', { name: 'Which folder has your series?' });
const scan = () => screen.getByRole('button', { name: 'Scan my folders' });

const picked = () => ({
  path: 'D:\\Media',
  subfolders: ['Anime', 'Films', 'Shows'],
});

test('from an empty app to a library, by choosing the folders', async () => {
  let isChosen = false;
  const library = madeUpLibrary({ movies: [{ movie: movie('Paper Boats', 2011) }] });
  const asked = rustAnswers({
    pick_main_folder: picked,
    choose_folders: () => {
      isChosen = true;
    },
    check_library: () => ({ ...NOTHING_NEW, added: 1 }),
    library: () => (isChosen ? library : null),
  });
  const user = userEvent.setup();
  openApp();

  await user.click(await screen.findByRole('link', { name: 'Choose folders' }));
  await user.click(screen.getByRole('button', { name: 'Choose the main folder' }));
  expect(await screen.findByText('D:\\Media')).toBeVisible();
  expect(scan()).toBeDisabled();

  await user.click(within(movies()).getByRole('radio', { name: 'Films' }));
  expect(scan()).toBeDisabled();
  await user.click(within(series()).getByRole('radio', { name: 'Shows' }));
  await user.click(scan());

  expect(await screen.findByText('Your library is ready')).toBeVisible();
  expect(screen.getByText('1 movie and 0 series')).toBeVisible();
  expect(asked).toContainEqual({
    command: 'choose_folders',
    args: { folders: { main: 'D:\\Media', movies: 'Films', series: 'Shows' } },
  });
});

test('one folder can not hold both the movies and the series', async () => {
  rustAnswers({ pick_main_folder: picked });
  const user = userEvent.setup();
  openApp('#/folders');

  await user.click(await screen.findByRole('button', { name: 'Choose the main folder' }));
  await user.click(await within(movies()).findByRole('radio', { name: 'Films' }));

  expect(within(series()).getByRole('radio', { name: 'Films' })).toBeDisabled();
  expect(within(series()).getByRole('radio', { name: 'Shows' })).toBeEnabled();
});

test('closing the folder window changes nothing', async () => {
  rustAnswers({ pick_main_folder: () => null });
  const user = userEvent.setup();
  openApp('#/folders');

  await user.click(await screen.findByRole('button', { name: 'Choose the main folder' }));

  expect(
    await screen.findByRole('button', { name: 'Choose the main folder' }),
  ).toBeEnabled();
  expect(screen.queryByRole('group')).not.toBeInTheDocument();
});

test('a main folder without two folders in it is explained', async () => {
  rustAnswers({
    pick_main_folder: () => ({ path: 'D:\\Films', subfolders: ['Paper Boats (2011)'] }),
  });
  const user = userEvent.setup();
  openApp('#/folders');

  await user.click(await screen.findByRole('button', { name: 'Choose the main folder' }));

  expect(
    await screen.findByText(
      'This folder needs two folders in it: one for your movies and one for your series.',
    ),
  ).toBeVisible();
  expect(screen.queryByRole('group')).not.toBeInTheDocument();
});

test('a problem while scanning is said in words, and the choice is kept', async () => {
  rustAnswers({
    pick_main_folder: picked,
    choose_folders: () => {
      throw { kind: 'folderMissing', path: 'D:\\Media\\Films' };
    },
  });
  const user = userEvent.setup();
  openApp('#/folders');
  await user.click(await screen.findByRole('button', { name: 'Choose the main folder' }));
  await user.click(await within(movies()).findByRole('radio', { name: 'Films' }));
  await user.click(within(series()).getByRole('radio', { name: 'Shows' }));

  await user.click(scan());

  expect(await screen.findByRole('alert')).toHaveTextContent(
    'D:\\Media\\Films is not there. If it is on another drive, connect it and scan again.',
  );
  expect(noticeMark(screen.getByRole('alert'))).toBe('danger');
  expect(within(movies()).getByRole('radio', { name: 'Films' })).toBeChecked();
  expect(scan()).toBeEnabled();
});
