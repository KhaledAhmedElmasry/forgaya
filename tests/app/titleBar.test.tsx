import { act, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import config from '../../src-tauri/tauri.conf.json';
import { madeUpLibrary, movie, NOTHING_NEW, rustAnswers } from '../setup/rust';
import { openApp } from './openApp';

const done = () => null;

function open(answers: Parameters<typeof rustAnswers>[0] = {}) {
  const asked = rustAnswers({
    library: () =>
      madeUpLibrary({
        movies: [
          {
            movie: movie('Paper Boats', 2011, {
              versions: [
                { path: 'Paper Boats 720p.mkv', size: 1 },
                { path: 'Paper Boats 1080p.mkv', size: 2 },
              ],
            }),
          },
        ],
      }),
    check_library: () => NOTHING_NEW,
    'plugin:window|minimize': done,
    'plugin:window|toggle_maximize': done,
    'plugin:window|close': done,
    ...answers,
  });
  return { asked: () => asked.map(({ command }) => command), user: userEvent.setup() };
}

test('Windows draws no bar of its own, because Forgaya has one', () => {
  for (const window of config.app.windows) {
    expect(window.decorations).toBe(false);
    // With it, Windows gives the window its shadow, and its round corners on Windows 11.
    expect(window.shadow).toBe(true);
  }
});

test.each([
  ['Minimize', 'plugin:window|minimize'],
  ['Maximize', 'plugin:window|toggle_maximize'],
  ['Close the window', 'plugin:window|close'],
])('%s does what it says', async (name, command) => {
  const { asked, user } = open();
  openApp('#/movies');

  await user.click(await screen.findByRole('button', { name }));

  expect(asked()).toContain(command);
});

test('a window that is maximized offers to go back to its size', async () => {
  let isMaximized = false;
  open({ 'plugin:window|is_maximized': () => isMaximized });
  openApp('#/movies');
  await screen.findByRole('button', { name: 'Maximize' });

  // Also when it was pulled to the edge of the screen, and no button was pressed.
  isMaximized = true;
  await act(async () => window.dispatchEvent(new Event('resize')));

  expect(await screen.findByRole('button', { name: 'Restore' })).toBeVisible();
  expect(screen.queryByRole('button', { name: 'Maximize' })).toBeNull();
});

test('the window is moved by the bar, and not by its buttons', async () => {
  open();
  openApp('#/movies');

  const button = await screen.findByRole('button', { name: 'Minimize' });
  const bar = button.closest('[data-tauri-drag-region]');
  expect(bar).toHaveAttribute('data-tauri-drag-region', 'deep');
  expect(button).not.toHaveAttribute('data-tauri-drag-region');
});

test('the keyboard skips them, as it does on every window', async () => {
  const { user } = open();
  openApp('#/movies');
  await screen.findByRole('button', { name: 'Minimize' });

  await user.tab();

  expect(screen.getByRole('searchbox')).toHaveFocus();
});

// A question holds back the page behind it, and the bar with it.
test('a question over the page has the bar too', async () => {
  const { asked, user } = open();
  openApp('#/movies/title/paperboats?year=2011');
  await user.click(await screen.findByRole('button', { name: 'Play' }));

  const dialog = await screen.findByRole('dialog');
  await user.click(within(dialog).getByRole('button', { name: 'Minimize' }));

  expect(asked()).toContain('plugin:window|minimize');
  expect(dialog).toBeInTheDocument();
});
