import { screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import { openApp } from './openApp';

const sidebar = () => screen.getByRole('navigation', { name: 'Main' });
const openPage = () => screen.getByRole('heading', { level: 1 });

test('the app opens on Home', async () => {
  openApp();

  expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent(
    'Your library is empty',
  );
  expect(within(sidebar()).getByRole('link', { current: 'page' })).toHaveTextContent(
    'Home',
  );
});

test.each([
  ['Movies', 'Movies', 'No movies yet'],
  ['Series', 'Series', 'No series yet'],
  ['Search', 'Search', 'Nothing to search yet'],
  ['Settings', 'Settings', 'Nothing to set up yet'],
])(
  'pressing %s opens its page and marks it in the sidebar',
  async (link, title, says) => {
    const user = userEvent.setup();
    openApp();

    await user.click(within(sidebar()).getByRole('link', { name: link }));

    expect(openPage()).toHaveTextContent(title);
    expect(screen.getByText(says)).toBeVisible();
    expect(within(sidebar()).getByRole('link', { current: 'page' })).toHaveTextContent(
      link,
    );
  },
);

test('the sidebar works with the keyboard alone', async () => {
  const user = userEvent.setup();
  openApp();

  await user.tab();
  await user.tab();
  expect(within(sidebar()).getByRole('link', { name: 'Movies' })).toHaveFocus();
  await user.keyboard('{Enter}');

  expect(openPage()).toHaveTextContent('Movies');
});

test('an address that does not exist leads to Home', async () => {
  openApp('#/nowhere');

  expect(await screen.findByText('Your library is empty')).toBeVisible();
});
