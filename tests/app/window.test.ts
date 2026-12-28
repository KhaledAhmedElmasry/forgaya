import { expect, test } from 'vitest';
import config from '../../src-tauri/tauri.conf.json';

// Windows would otherwise keep emails, and maybe keys, in a file of its own and offer them
// to whoever types next.
test('the window keeps nothing of what is typed in it', () => {
  for (const window of config.app.windows) {
    expect(window.generalAutofillEnabled).toBe(false);
  }
});
