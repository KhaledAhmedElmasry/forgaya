import { clearMocks, mockIPC } from '@tauri-apps/api/mocks';
import { screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { openApp } from './openApp';

test('Settings shows the version that Rust reports', async () => {
  openApp('#/settings');

  expect(await screen.findByText('Version 9.8.7')).toBeVisible();
});

test('Settings still opens when Rust does not answer', async () => {
  clearMocks();
  mockIPC(() => {
    throw new Error('no answer');
  });
  openApp('#/settings');

  expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent('Settings');
  expect(screen.queryByText(/^Version/)).not.toBeInTheDocument();
});
