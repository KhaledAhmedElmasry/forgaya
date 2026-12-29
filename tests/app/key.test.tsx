import { act, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import { noticeMark } from '../setup/noticeMark';
import { madeUpLibrary, movie, NOTHING_NEW, rustAnswers } from '../setup/rust';
import { openApp } from './openApp';

const LIBRARY = () => madeUpLibrary({ movies: [{ movie: movie('Paper Boats', 2011) }] });
const section = () => screen.findByRole('region', { name: 'Names and posters' });

test('Home leads to the key, which is saved and starts the matching', async () => {
  let isSaved = false;
  const asked = rustAnswers({
    library: LIBRARY,
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => isSaved,
    open_tmdb_key_page: () => true,
    save_tmdb_key: () => {
      isSaved = true;
    },
    match_titles: () => ({ done: 1, total: 1 }),
  });
  const user = userEvent.setup();
  openApp();

  await user.click(await screen.findByRole('link', { name: 'Add your TMDB key' }));
  const key = within(await section());
  await user.click(key.getByRole('button', { name: 'Open the key page on TMDB' }));
  expect(asked.at(-1)?.command).toBe('open_tmdb_key_page');

  const box = key.getByLabelText('Your TMDB key');
  expect(box).toHaveAttribute('type', 'password');
  await user.type(box, 'made-up-key');
  await user.click(key.getByRole('button', { name: 'Save key' }));

  expect(await key.findByText(/^Your key is saved in the password store/)).toBeVisible();
  expect(asked).toContainEqual({
    command: 'save_tmdb_key',
    args: { key: 'made-up-key' },
  });
  await waitFor(() =>
    expect(asked.some(({ command }) => command === 'match_titles')).toBe(true),
  );
  expect(document.body.innerHTML).not.toContain('made-up-key');
});

test('a wrong key is not saved, and it says so beside the box', async () => {
  rustAnswers({
    library: LIBRARY,
    check_library: () => NOTHING_NEW,
    save_tmdb_key: () => {
      throw { kind: 'keyRefused' };
    },
  });
  const user = userEvent.setup();
  openApp('#/settings');

  const key = within(await section());
  await user.type(key.getByLabelText('Your TMDB key'), 'wrong{Enter}');

  expect(await key.findByRole('alert')).toHaveTextContent(
    'TMDB does not accept this key.',
  );
  expect(noticeMark(key.getByRole('alert'))).toBe('danger');
  expect(key.getByLabelText('Your TMDB key')).toHaveValue('wrong');
});

test('the browser that does not open is no dead end', async () => {
  rustAnswers({ open_tmdb_key_page: () => false });
  const user = userEvent.setup();
  openApp('#/settings');

  const key = within(await section());
  await user.click(key.getByRole('button', { name: 'Open the key page on TMDB' }));

  expect(await key.findByText(/themoviedb\.org\/settings\/api/)).toBeVisible();
});

test('removing the key asks first, and says what goes with it', async () => {
  let isSaved = true;
  const asked = rustAnswers({
    library: LIBRARY,
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => isSaved,
    match_titles: () => ({ done: 0, total: 0 }),
    forget_tmdb_key: () => {
      isSaved = false;
    },
  });
  const user = userEvent.setup();
  openApp('#/settings');
  const key = within(await section());

  await user.click(await key.findByRole('button', { name: 'Remove key' }));
  expect(key.getByText(/^The names and posters from TMDB go too/)).toBeVisible();
  expect(asked.some(({ command }) => command === 'forget_tmdb_key')).toBe(false);
  await user.click(key.getByRole('button', { name: 'Keep it' }));
  await user.click(key.getByRole('button', { name: 'Remove key' }));
  // What deletes something has a red line, and never a red fill.
  const remove = key.getByRole('button', { name: 'Remove it' });
  expect(remove).toHaveClass('border', 'border-danger', 'text-text');
  await user.click(remove);

  expect(await key.findByLabelText('Your TMDB key')).toBeVisible();
});

test('without the internet, the library stays and Settings can try again', async () => {
  let runs = 0;
  rustAnswers({
    library: LIBRARY,
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    match_titles: () => {
      runs += 1;
      if (runs === 1) {
        throw { kind: 'tmdbUnreachable' };
      }
      return { done: 1, total: 1 };
    },
  });
  const user = userEvent.setup();
  openApp('#/settings');

  const key = within(await section());
  const problem = await key.findByText(/^TMDB can not be reached/);
  expect(problem).toBeVisible();
  expect(noticeMark(problem)).toBe('danger');
  await user.click(key.getByRole('button', { name: 'Try again' }));

  await waitFor(() => expect(key.queryByText(/^TMDB can not/)).not.toBeInTheDocument());
  expect(runs).toBe(2);
});

test('About gives credit to TMDB in the words it asks for', async () => {
  openApp('#/settings');

  const about = within(await screen.findByRole('region', { name: 'About' }));

  expect(about.getByRole('img', { name: 'TMDB' })).toBeVisible();
  expect(
    about.getByText(
      'This application uses TMDB and the TMDB APIs but is not endorsed, certified, or otherwise approved by TMDB.',
    ),
  ).toBeVisible();
});

test('a key that can not be removed says why', async () => {
  rustAnswers({
    library: LIBRARY,
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    match_titles: () => ({ done: 0, total: 0 }),
    forget_tmdb_key: () => {
      throw { kind: 'keyStoreUnusable', details: 'locked' };
    },
  });
  const user = userEvent.setup();
  openApp('#/settings');
  const key = within(await section());

  await user.click(await key.findByRole('button', { name: 'Remove key' }));
  await user.click(key.getByRole('button', { name: 'Remove it' }));

  expect(
    await key.findByText('Forgaya could not use the password store of Windows: locked.'),
  ).toBeVisible();
});

test('a key that TMDB is still checking can not be cancelled half way', async () => {
  rustAnswers({
    library: LIBRARY,
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    match_titles: () => ({ done: 0, total: 0 }),
    save_tmdb_key: () => new Promise(() => {}),
  });
  const user = userEvent.setup();
  openApp('#/settings');
  const key = within(await section());
  await user.click(await key.findByRole('button', { name: 'Change key' }));
  expect(key.getByRole('button', { name: 'Cancel' })).toBeEnabled();

  await user.type(key.getByLabelText('Your TMDB key'), 'made-up-key{Enter}');

  expect(key.getByRole('button', { name: 'Asking TMDB…' })).toBeDisabled();
  expect(key.getByRole('button', { name: 'Cancel' })).toBeDisabled();
});

test('the keyboard stays with the key through every step', async () => {
  let isSaved = true;
  rustAnswers({
    library: LIBRARY,
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => isSaved,
    match_titles: () => ({ done: 0, total: 0 }),
    save_tmdb_key: () => {
      isSaved = true;
    },
    forget_tmdb_key: () => {
      isSaved = false;
    },
  });
  const user = userEvent.setup();
  openApp('#/settings');
  const region = await section();
  const key = within(region);
  const press = async (name: string) => {
    const button = await key.findByRole('button', { name });
    act(() => button.focus());
    await user.keyboard('{Enter}');
    await waitFor(() => expect(button).not.toBeInTheDocument());
    await waitFor(() => expect(region).toContainElement(focused()));
  };

  await press('Change key');
  await press('Cancel');
  await press('Remove key');
  await press('Keep it');
  await press('Remove key');
  await press('Remove it');
  await user.type(key.getByLabelText('Your TMDB key'), 'made-up-key');
  await press('Save key');
});

const focused = () => document.activeElement as HTMLElement;
