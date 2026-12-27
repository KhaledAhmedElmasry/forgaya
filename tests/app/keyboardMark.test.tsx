import { screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import { openApp } from './openApp';

const page = document.documentElement;

test('the page knows whether the viewer uses the keyboard or the mouse', async () => {
  const user = userEvent.setup();
  openApp();
  expect(page).not.toHaveAttribute('data-keyboard');

  await user.tab();
  expect(page).toHaveAttribute('data-keyboard');

  await user.click(await screen.findByRole('link', { name: 'Movies' }));
  expect(page).not.toHaveAttribute('data-keyboard');

  // It goes with a press of the mouse, or leads to another window.
  await user.keyboard('{Control}{Alt}');
  expect(page).not.toHaveAttribute('data-keyboard');
});
