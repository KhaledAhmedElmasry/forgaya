import { screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { rustAnswers } from '../setup/rust';
import { openApp } from './openApp';

test('Settings shows the version that Rust reports', async () => {
  openApp('#/settings');

  expect(await screen.findByText('Version 9.8.7')).toBeVisible();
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
