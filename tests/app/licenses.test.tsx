import { screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, test, vi } from 'vitest';
import { madeUpLibrary, NOTHING_NEW, rustAnswers } from '../setup/rust';
import { openApp } from './openApp';

afterEach(() => vi.unstubAllGlobals());

async function open(answer: Response) {
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue(answer));
  rustAnswers({
    library: () => madeUpLibrary(),
    check_library: () => NOTHING_NEW,
  });
  openApp('#/settings');
  const name = 'Licenses of the parts in Forgaya';
  await userEvent.click(await screen.findByRole('link', { name }));
  await screen.findByRole('heading', { level: 1, name });
}

test('About leads to the licenses of what Forgaya is made with, and back', async () => {
  await open(new Response('wick 1.0.0 (MIT)'));

  expect(await screen.findByText('wick 1.0.0 (MIT)')).toBeVisible();

  await userEvent.click(
    within(screen.getByRole('main')).getByRole('link', { name: 'Settings' }),
  );
  expect(
    await screen.findByRole('heading', { level: 1, name: 'Settings' }),
  ).toBeVisible();
});

test('it says so when the licenses are not there', async () => {
  await open(new Response('', { status: 404 }));

  expect(await screen.findByText(/can not be read/)).toBeVisible();
});
