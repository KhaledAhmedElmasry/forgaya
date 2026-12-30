import type { Channel } from '@tauri-apps/api/core';
import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { UpdateProgress } from '@/shared/bridge/updates';
import { madeUpLibrary, NOTHING_NEW, rustAnswers } from '../setup/rust';
import { madeUpAccount } from '../setup/trackit';
import { openApp } from './openApp';

const NEWER = () => ({ version: '10.0.0' });
const never = () => new Promise(() => {});
const press = (name: string, place: { getByRole: typeof screen.getByRole } = screen) =>
  userEvent.click(place.getByRole('button', { name }));

test('a newer version is offered when Forgaya opens', async () => {
  rustAnswers({ look_for_update: NEWER });
  openApp();

  const dialog = await screen.findByRole('dialog', { name: 'Forgaya 10.0.0 is ready' });
  expect(dialog).toHaveTextContent('closes and opens again by itself');
  expect(within(dialog).getByRole('button', { name: 'Update now' })).toBeVisible();
});

test('nothing is said on opening when this is the newest version', async () => {
  const asked = rustAnswers();
  openApp();

  await waitFor(() =>
    expect(asked.map(({ command }) => command)).toContain('look_for_update'),
  );
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
});

test('nothing is said on opening when nobody could be asked', async () => {
  rustAnswers({
    look_for_update: () => {
      throw { kind: 'updatesUnreachable' };
    },
  });
  openApp('#/settings');

  expect(await screen.findByText('Version 9.8.7')).toBeVisible();
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
});

test('a version without updates says so, and has no button that can not work', async () => {
  rustAnswers({
    look_for_update: () => {
      throw { kind: 'updatesOff' };
    },
  });
  openApp('#/settings');

  expect(
    await screen.findByText(/^Automatic updates are not switched on yet\./),
  ).toBeVisible();
  expect(screen.queryByRole('button', { name: 'Check for updates' })).toBeNull();
  expect(screen.queryByRole('alert')).toBeNull();
});

test('an update that waits until later can still be had in Settings', async () => {
  const asked = rustAnswers({ look_for_update: NEWER, install_update: never });
  openApp('#/settings');
  await press('Later', within(await screen.findByRole('dialog')));

  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(asked.map(({ command }) => command)).not.toContain('install_update');
  expect(screen.getByText('Forgaya 10.0.0 is ready.')).toBeVisible();

  await press('Update now');
  expect(asked.map(({ command }) => command)).toContain('install_update');
});

test('the download says how far it is, and that Forgaya closes', async () => {
  let progress: Channel<UpdateProgress> | undefined;
  rustAnswers({
    look_for_update: NEWER,
    install_update: (args) => {
      progress = (args as { progress: Channel<UpdateProgress> }).progress;
      return never();
    },
  });
  openApp();
  const dialog = await screen.findByRole('dialog');
  await press('Update now', within(dialog));

  expect(within(dialog).getByRole('status')).toHaveTextContent('Downloading…');
  expect(within(dialog).queryByRole('button', { name: 'Update now' })).toBeNull();
  progress?.onmessage({ done: 45, total: 100 });
  await waitFor(() =>
    expect(within(dialog).getByRole('status')).toHaveTextContent('Downloading… 45%'),
  );
  progress?.onmessage({ done: 60, total: null });
  await waitFor(() =>
    expect(within(dialog).getByRole('status')).toHaveTextContent(/^Downloading…$/),
  );
  progress?.onmessage({ done: 100, total: 100 });
  await waitFor(() =>
    expect(within(dialog).getByRole('status')).toHaveTextContent('Forgaya closes now'),
  );
});

test.each([
  [{ kind: 'videoIsPlaying' }, 'Close the video in VLC first, then update.'],
  [{ kind: 'codesNotSaved' }, 'Save your recovery codes first, then update.'],
  [{ kind: 'updateNotSigned' }, 'It was not installed.'],
])('%o is said, and the viewer can try again', async (problem, words) => {
  let isInTheWay = true;
  rustAnswers({
    look_for_update: NEWER,
    install_update: () => {
      if (isInTheWay) {
        throw problem;
      }
      return never();
    },
  });
  openApp();
  const dialog = await screen.findByRole('dialog');

  await press('Update now', within(dialog));
  expect(await within(dialog).findByRole('alert')).toHaveTextContent(words);

  isInTheWay = false;
  await press('Update now', within(dialog));
  expect(await within(dialog).findByRole('status')).toHaveTextContent('Downloading…');
  expect(within(dialog).queryByRole('alert')).not.toBeInTheDocument();
});

test('Settings looks for an update when it is asked to', async () => {
  let newest: unknown = null;
  rustAnswers({ look_for_update: () => newest });
  openApp('#/settings');

  await userEvent.click(await screen.findByRole('button', { name: 'Check for updates' }));
  expect(await screen.findByText('This is the newest version.')).toBeVisible();

  newest = NEWER();
  await press('Check for updates');
  expect(await screen.findByText('Forgaya 10.0.0 is ready.')).toBeVisible();
  // The viewer looks at it already, so nothing has to come over the page.
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
});

test.each([
  [{ kind: 'updatesUnreachable' }, 'Check your internet'],
  [{ kind: 'updatesMissing' }, 'Try again later'],
  [{ kind: 'updatesStrange', details: 'made up' }, 'made up'],
])('Settings says why it could not look: %o', async (problem, words) => {
  rustAnswers({
    look_for_update: () => {
      throw problem;
    },
  });
  openApp('#/settings');

  await userEvent.click(await screen.findByRole('button', { name: 'Check for updates' }));
  expect(await screen.findByRole('alert')).toHaveTextContent(words);
});

test('opened again from near the clock, it looks for an update and for new files', async () => {
  let newest: unknown = null;
  const rust = madeUpAccount();
  const asked = rustAnswers({
    look_for_update: () => newest,
    library: () => madeUpLibrary(),
    check_library: () => NOTHING_NEW,
    follow_account: rust.follow_account,
  });
  const times = (name: string) => asked.filter(({ command }) => command === name).length;
  openApp();
  await waitFor(() => expect(times('check_library')).toBe(1));

  newest = NEWER();
  await rust.opensAgain();

  expect(await screen.findByRole('dialog')).toHaveAccessibleName(
    'Forgaya 10.0.0 is ready',
  );
  await waitFor(() => expect(times('check_library')).toBe(2));
});

test('a download goes on when Forgaya is opened again meanwhile', async () => {
  const rust = madeUpAccount();
  const asked = rustAnswers({
    look_for_update: NEWER,
    install_update: never,
    follow_account: rust.follow_account,
  });
  openApp();
  const dialog = await screen.findByRole('dialog');
  await press('Update now', within(dialog));

  await rust.opensAgain();

  expect(within(dialog).getByRole('status')).toHaveTextContent('Downloading…');
  const looks = asked.filter(({ command }) => command === 'look_for_update');
  expect(looks).toHaveLength(1);
});

test('opened again before folders were chosen, it scans nothing', async () => {
  const rust = madeUpAccount();
  const asked = rustAnswers({ follow_account: rust.follow_account });
  openApp();
  await screen.findByRole('link', { name: 'Home' });

  await rust.opensAgain();

  expect(asked.map(({ command }) => command)).not.toContain('check_library');
});
