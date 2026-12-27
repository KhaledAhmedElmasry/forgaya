import { createServer, type ServerResponse } from 'node:http';
import type { AddressInfo } from 'node:net';
import { answerOf } from './madeUpTmdb';
import { drawPoster } from './posters';

/** The only key that the stand-in accepts. It opens nothing else. */
export const MADE_UP_KEY = 'made-up-key-for-tests';

const PICTURES = '/t/p/w342';

export type FakeTmdb = {
  address: string;
  /** Every address it was asked for. */
  asked: string[];
  /** Keeps the pictures back, as on a slow connection, until they are let go. */
  holdPictures: () => void;
  letPicturesGo: () => void;
  stop: () => Promise<void>;
};

/** Starts a small web server on this computer that stands in for TMDB. */
export async function startFakeTmdb(port = 0): Promise<FakeTmdb> {
  const asked: string[] = [];
  let pictures = Promise.resolve();
  let letPicturesGo = () => {};

  const server = createServer(async ({ url = '' }, response) => {
    asked.push(url);
    const { pathname, searchParams } = new URL(url, 'http://tmdb');
    if (pathname.startsWith(PICTURES)) {
      await pictures;
      sendPicture(response, pathname.slice(PICTURES.length));
    } else if (searchParams.get('api_key') !== MADE_UP_KEY) {
      sendJson(response, 401, { status_code: 7, status_message: 'Invalid API key.' });
    } else {
      const answer = answerOf(pathname.replace(/^\/3\//, ''), searchParams);
      sendJson(response, answer ? 200 : 404, answer ?? { status_code: 34 });
    }
  });
  await new Promise<void>((ready) => server.listen(port, '127.0.0.1', ready));

  return {
    address: `http://127.0.0.1:${(server.address() as AddressInfo).port}`,
    asked,
    holdPictures: () => {
      pictures = new Promise((ready) => {
        letPicturesGo = ready;
      });
    },
    letPicturesGo: () => letPicturesGo(),
    stop: async () => {
      letPicturesGo();
      server.closeAllConnections();
      await new Promise((stopped) => server.close(stopped));
    },
  };
}

function sendJson(response: ServerResponse, status: number, body: object) {
  response.writeHead(status, { 'Content-Type': 'application/json' });
  response.end(JSON.stringify(body));
}

const drawn = new Map<string, Buffer | null>();

function sendPicture(response: ServerResponse, name: string) {
  const picture = drawn.get(name) ?? drawPoster(name);
  drawn.set(name, picture);
  response.writeHead(picture ? 200 : 404, { 'Content-Type': 'image/png' });
  response.end(picture);
}
