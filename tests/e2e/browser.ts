import { existsSync, readFileSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';

const OPENS_WITHIN = 10_000;

/** Stands in for the browser of the viewer. The app writes each address into `file`. */
export function testBrowser(folder: string) {
  const file = join(folder, 'browser.txt');

  /** The page that the app opened last. */
  const opened = async () => {
    for (const end = Date.now() + OPENS_WITHIN; Date.now() < end; await wait(50)) {
      const page = existsSync(file) ? readFileSync(file, 'utf8') : '';
      if (page !== '') {
        rmSync(file);
        return page;
      }
    }
    throw new Error('the app opened no page in the browser');
  };

  return {
    file,
    opened,
    /** Goes to the page that the app opened, and gives the address where that ends. */
    follow: async () => {
      const { url } = await fetch(await opened());
      return new URL(url);
    },
  };
}
