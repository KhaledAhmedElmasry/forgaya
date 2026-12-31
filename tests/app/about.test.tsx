import { screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { madeUpLibrary, NOTHING_NEW, rustAnswers } from '../setup/rust';
import { EMAIL, signedIn } from '../setup/trackit';
import { openApp } from './openApp';

test('Settings shows the version that Rust reports', async () => {
  openApp('#/settings');

  expect(await screen.findByText('Version 9.8.7')).toBeVisible();
});

test('each thing that Settings can do says what it is for, beside its button', async () => {
  rustAnswers({
    library: () => madeUpLibrary(),
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    match_titles: () => ({ done: 0, total: 0 }),
    follow_account: () => signedIn(),
  });
  openApp('#/settings');
  const row = async (name: string) =>
    (await screen.findByRole('button', { name })).closest('[data-row]');

  expect(await row('Scan again')).toHaveTextContent(/^New files.*The scan took/);
  expect(await row('Change key')).toHaveTextContent(/^Your TMDB key.*password store/);
  expect(await row('Check now')).toHaveTextContent(EMAIL);
  expect(await row('Get new codes')).toHaveTextContent(/^Recovery codes/);
  expect(await row('Open Trackema')).toHaveTextContent(/^Trackema in your browser/);
  // What takes something away is less than a button, beside the one of its row.
  expect(await row('Remove key')).toBe(await row('Change key'));
  expect(await row('Log out')).toBe(await row('Check now'));
});

test('Settings still opens when Rust gives no proper answer, and says so', async () => {
  const fail = () => {
    throw 'the command was refused';
  };
  rustAnswers({ library: fail, 'plugin:app|version': fail });
  openApp('#/settings');

  expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent('Settings');
  expect(await screen.findByRole('alert')).toHaveTextContent(
    'Something went wrong in Forgaya: the command was refused.',
  );
  expect(screen.queryByText(/^Version/)).not.toBeInTheDocument();
});
