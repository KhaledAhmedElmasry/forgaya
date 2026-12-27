import type { AppWindow } from './appWindow';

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
