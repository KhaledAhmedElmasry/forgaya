import { expect, vi } from 'vitest';
import type { AppWindow } from './appWindow';
import { MADE_UP_KEY } from './fakeTmdb';

/** Chooses the folders of madeUpMedia.ts, up to the button that starts the scan. */
export async function fillInFolders(app: AppWindow, media: string) {
  await app.press('//main//a[. = "Choose folders"]');
  // The folder window belongs to the system, and this test can not press its
  // buttons. So only its answer is given here, and everything else is real.
  await app.page.executeScript(
    `const ask = window.fetch;
     const headers = { 'Content-Type': 'application/json', 'Tauri-Response': 'ok' };
     const answer = JSON.stringify(arguments[0]);
     window.fetch = (address, ...rest) =>
       String(address).endsWith('/pick_main_folder')
         ? Promise.resolve(new Response(answer, { headers }))
         : ask(address, ...rest);`,
    { path: media, subfolders: ['Films', 'Other', 'Shows'] },
  );

  await app.press('//button[. = "Choose the main folder"]');
  await app.press('//fieldset[contains(., "movies")]//label[. = "Films"]');
  await app.press('//fieldset[contains(., "series")]//label[. = "Shows"]');
  await app.see('//button[. = "Scan my folders" and not(@disabled)]');
}

/** Finds the rows of episodes that show a play button, and those that are lighter. */
export const ROWS = `
  const numbers = (is) =>
    [...document.querySelectorAll('ol > li')]
      .filter(is)
      .map((row) => row.innerText.trim().split('\\n')[0]);
  const color = (row) => getComputedStyle(row).backgroundColor;
  const probe = document.body.appendChild(document.createElement('i'));
  probe.style.background = 'var(--color-raised)';
  const raised = color(probe);
  probe.remove();
  return {
    button: numbers((row) => {
      const button = [...row.querySelectorAll('span[aria-hidden=true]')].find((one) => one.querySelector(':scope > svg'));
      return button !== undefined && getComputedStyle(button).opacity !== '0';
    }),
    lighter: numbers((row) => color(row) === raised),
    next: numbers((row) => row.hasAttribute('aria-current')),
  };
`;

/** Saves the key, and waits until all names, pictures and episodes are there. */
export async function getNames(app: AppWindow) {
  await app.open('Settings');
  await app.type('//input[@name = "key"]', MADE_UP_KEY);
  await app.press('//button[. = "Save key"]');
  await app.see('//p[starts-with(., "Your key is saved")]');

  await app.open('Home');
  await vi.waitFor(async () => expect(await app.words()).not.toContain('Getting names'), {
    timeout: 25_000,
    interval: 200,
  });
}
