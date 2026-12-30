import { createHash } from 'node:crypto';
import { afterEach, beforeEach, expect, test } from 'vitest';
import calls from '../../crates/trackit/tests/agreed/calls.json' with { type: 'json' };
import { type FakeTrackIt, startFakeTrackIt } from './fakeTrackIt';

const EMAIL = 'viewer@example.com';
const PASSWORD = 'madeup1234';
const DAY = 24 * 60 * 60;
const now = () => Math.floor(Date.now() / 1000);

let trackit: FakeTrackIt;
beforeEach(async () => {
  trackit = await startFakeTrackIt();
});
afterEach(() => trackit.stop());

type Body = {
  success: boolean;
  data?: { items?: unknown[]; user?: unknown; recoveryCodes?: string[] };
  error?: { code: string; message: string };
};

async function ask(method: string, path: string, body?: object, cookie = '') {
  const response = await fetch(`${trackit.address}${path}`, {
    method,
    headers: { 'Content-Type': 'application/json', Cookie: cookie },
    body: body && JSON.stringify(body),
  });
  const given = response.headers.get('set-cookie');
  return {
    status: response.status,
    cookie: given?.split(';')[0] ?? null,
    body: (await response.json()) as Body,
  };
}

async function signIn() {
  trackit.addAccount(EMAIL, PASSWORD);
  const { cookie } = await ask('POST', '/api/auth/login', {
    email: EMAIL,
    password: PASSWORD,
  });
  const send = (...changes: object[]) =>
    ask('POST', '/api/sync', { changes }, cookie ?? '');
  const everything = () => ask('GET', '/api/sync', undefined, cookie ?? '');
  return { cookie: cookie ?? '', send, everything, account: trackit.account(EMAIL) };
}

const kites = (...videos: object[]) => ({
  tmdbId: 101,
  mediaType: 'movie',
  title: 'A Thousand Kites',
  posterPath: '/kites-1.png',
  yearRange: '2014',
  videos,
});
const lights = (...videos: object[]) => ({
  tmdbId: 202,
  mediaType: 'tv',
  title: 'Northern Lights',
  posterPath: '/aurora-1.png',
  yearRange: '2015 - 2019',
  videos,
});

type Sent = { mediaType?: unknown; without?: string[] };

/** The table holds what is different from one of its two examples. */
function whole({ without = [], ...change }: Sent) {
  const example = change.mediaType === 'tv' ? calls.titles.tv : calls.titles.movie;
  return Object.fromEntries(
    Object.entries({ ...example, ...change }).filter(([name]) => !without.includes(name)),
  );
}

test.each(Object.entries(calls.refused))(
  'like the real TrackIt, it refuses this: %s',
  async (_, changes) => {
    const { send, everything } = await signIn();

    const { status, body } = await send(...changes.map(whole));

    expect([status, body.error?.code]).toEqual([400, 'VALIDATION_ERROR']);
    expect((await everything()).body.data?.items).toEqual([]);
  },
);

test.each(Object.entries(calls.kept))(
  'like the real TrackIt, it keeps this right: %s',
  async (_, { send: sent, items }) => {
    const { send, everything } = await signIn();

    for (const changes of sent) {
      expect((await send(...changes.map(whole))).status).toBe(200);
    }

    const time = expect.any(Number);
    expect((await everything()).body.data?.items).toEqual(
      items.map((item) => ({
        ...item,
        ...(item.mediaType === 'tv' ? { notify: true, title: expect.any(String) } : {}),
        addedAt: time,
        changedAt: time,
      })),
    );
  },
);

test('signing up gives ten codes and a sign-in, and an address only once', async () => {
  const first = await ask('POST', '/api/auth/signup', {
    email: EMAIL,
    password: PASSWORD,
  });

  expect(first.body.success).toBe(true);
  expect(new Set(first.body.data?.recoveryCodes).size).toBe(10);
  const { body } = await ask('GET', '/api/sync', undefined, first.cookie ?? '');
  expect(body.data).toEqual({
    user: { email: EMAIL, isVerified: false },
    canRemove: true,
    canNotify: true,
    items: [],
  });

  const second = await ask('POST', '/api/auth/signup', {
    email: EMAIL,
    password: PASSWORD,
  });
  expect(second.body.error?.code).toBe('CONFLICT');
  expect(second.cookie).toBeNull();
});

test.each(['short1', 'onlyletters', '1234567890'])(
  'the password %s is refused',
  async (password) => {
    const { body, cookie } = await ask('POST', '/api/auth/signup', {
      email: EMAIL,
      password,
    });

    expect(body.error?.code).toBe('VALIDATION_ERROR');
    expect(cookie).toBeNull();
  },
);

test('an address in capital letters is the same one', async () => {
  trackit.addAccount(EMAIL, PASSWORD);

  const { status } = await ask('POST', '/api/auth/login', {
    email: ' Viewer@Example.com ',
    password: PASSWORD,
  });

  expect(status).toBe(200);
});

test('a wrong password signs nobody in', async () => {
  trackit.addAccount(EMAIL, PASSWORD);

  const { status, body, cookie } = await ask('POST', '/api/auth/login', {
    email: EMAIL,
    password: 'madeup9999',
  });

  expect([status, body.error?.code, cookie]).toEqual([401, 'UNAUTHORIZED', null]);
});

test('signing out ends that sign-in, and no other', async () => {
  const one = await signIn();
  const other = await ask('POST', '/api/auth/login', {
    email: EMAIL,
    password: PASSWORD,
  });

  await ask('POST', '/api/auth/logout', undefined, one.cookie);

  expect((await one.everything()).body.error?.code).toBe('UNAUTHORIZED');
  expect((await ask('GET', '/api/sync', undefined, other.cookie ?? '')).status).toBe(200);
  one.account.endSignIns();
  expect((await ask('GET', '/api/sync', undefined, other.cookie ?? '')).status).toBe(401);
});

test('a movie is added when it is started, and its place comes back', async () => {
  const { send, everything, account } = await signIn();
  const position = { seconds: 40, length: 100 };

  const { body } = await send(kites({ at: 1000, position }));

  const item = {
    tmdbId: 101,
    mediaType: 'movie',
    addedAt: expect.any(Number),
    changedAt: expect.any(Number),
    watched: false,
    watchedEpisodes: [],
    positions: [{ ...position, at: 1000 }],
  };
  expect(body.data?.items).toEqual([item]);
  expect((await everything()).body.data?.items).toEqual([item]);
  expect(account.find('movie', 101)).toMatchObject({
    title: 'A Thousand Kites',
    posterPath: '/kites-1.png',
    yearRange: '2014',
  });
  expect(account.state('movie', 101)).toBe('currentlyWatching');
  expect(account.place('movie', 101)).toEqual({ ...position, at: 1000 });
});

test('a title that was only marked as not watched is left out', async () => {
  const { send, account } = await signIn();

  const { body } = await send(
    kites({ at: 1000, watched: false, position: null }),
    lights({ season: 1, episode: 1, at: 1000, watched: false }),
  );

  expect(body.data?.items).toEqual([]);
  expect(account.find('movie', 101)).toBeUndefined();
});

test('watched is no switch, and sending it again changes nothing', async () => {
  const { send, account } = await signIn();
  const watched = kites({ at: 1000, watched: true, position: null });
  await send(watched);
  const item = account.find('movie', 101);
  if (item) {
    item.changedAt = 5;
  }

  await send(watched);
  expect(account.isWatched('movie', 101)).toBe(true);
  expect(account.state('movie', 101)).toBe('watched');
  expect(item?.changedAt).toBe(5);

  await send(kites({ at: 1001, watched: false }));
  expect(account.isWatched('movie', 101)).toBe(false);
  expect(account.state('movie', 101)).toBe('wantToWatch');
  expect(item?.changedAt).toBeCloseTo(now(), -1);
});

test('what is left out stays, and an older place is ignored', async () => {
  const { send, everything } = await signIn();
  const place = async () => {
    const [item] = (await everything()).body.data?.items ?? [];
    return (item as { positions: object[] }).positions;
  };
  await send(kites({ at: 1000, position: { seconds: 40, length: 100 } }));

  await send(kites({ at: 1100, watched: false }));
  expect(await place()).toEqual([{ seconds: 40, length: 100, at: 1000 }]);
  await send(kites({ at: 900, position: { seconds: 10, length: 100 } }));
  await send(kites({ at: 900, position: null }));
  expect(await place()).toEqual([{ seconds: 40, length: 100, at: 1000 }]);

  await send(kites({ at: 1000, position: null }));
  expect(await place()).toEqual([]);
});

test('watched episodes come as ranges, with the specials as season 0', async () => {
  const { send, everything } = await signIn();
  const watched = (season: number, episode: number) => ({
    season,
    episode,
    at: 1000,
    watched: true,
  });

  await send(
    lights(...[7, 1, 2, 3, 5, 4].map((episode) => watched(1, episode)), watched(0, 2), {
      season: 1,
      episode: 6,
      at: 1000,
      position: { seconds: 90, length: 2700 },
    }),
  );

  expect((await everything()).body.data?.items).toMatchObject([
    {
      watched: false,
      watchedEpisodes: [
        { season: 0, ranges: [[2, 2]] },
        {
          season: 1,
          ranges: [
            [1, 5],
            [7, 7],
          ],
        },
      ],
      positions: [{ season: 1, episode: 6, seconds: 90, length: 2700, at: 1000 }],
    },
  ]);
});

test('a title that is removed and added again has a new time', async () => {
  const { send, account } = await signIn();
  await send(kites({ at: 1000, watched: true }));
  const first = account.find('movie', 101);
  if (first) {
    first.addedAt = 5;
  }

  account.remove('movie', 101);
  await send(kites({ at: 1100, watched: true }));

  expect(account.find('movie', 101)?.addedAt).toBeCloseTo(now(), -1);
});

test('a tick on the website takes the place away', async () => {
  const { send, account } = await signIn();
  await send(kites({ at: 1000, position: { seconds: 40, length: 100 } }));

  account.setWatched({ mediaType: 'movie', tmdbId: 101 }, true);

  expect(account.place('movie', 101)).toBeUndefined();
});

test('what the viewer does on the website is in the next answer', async () => {
  const { everything, account } = await signIn();
  const items = async () => (await everything()).body.data?.items;

  account.setWatched({ mediaType: 'movie', tmdbId: 101 }, true);
  account.setWatched({ mediaType: 'tv', tmdbId: 202 }, true, { season: 1, episode: 2 });
  expect(await items()).toMatchObject([
    { tmdbId: 101, watched: true },
    { tmdbId: 202, watchedEpisodes: [{ season: 1, ranges: [[2, 2]] }] },
  ]);

  account.setWatched({ mediaType: 'movie', tmdbId: 101 }, false);
  account.remove('tv', 202);
  account.confirmEmail();
  expect(await items()).toMatchObject([{ tmdbId: 101, watched: false }]);
  expect((await everything()).body.data?.user).toEqual({
    email: EMAIL,
    isVerified: true,
  });
});

test('too much at once, and what makes no sense, is refused and changes nothing', async () => {
  const { send, account } = await signIn();
  const code = async (...changes: object[]) => (await send(...changes)).body.error?.code;
  const many = (count: number, item: (index: number) => object) =>
    Array.from({ length: count }, (_, index) => item(index + 1));
  const started = { at: 1000, watched: true };

  expect(await code(...many(101, (tmdbId) => ({ ...kites(started), tmdbId })))).toBe(
    'VALIDATION_ERROR',
  );
  expect(
    await code(lights(...many(2001, (episode) => ({ season: 1, episode, ...started })))),
  ).toBe('VALIDATION_ERROR');
  expect(await code(kites({ season: 1, episode: 1, ...started }))).toBe(
    'VALIDATION_ERROR',
  );
  expect(await code(kites(started), lights(started))).toBe('VALIDATION_ERROR');
  expect(await code(kites({ at: 1.5, watched: true }))).toBe('VALIDATION_ERROR');

  expect(account.titles()).toEqual([]);
  const most = await send(...many(100, (tmdbId) => ({ ...kites(started), tmdbId })));
  expect(most.body.data?.items).toHaveLength(100);
});

test('a sign-in that is almost over is renewed', async () => {
  const { everything, account, cookie } = await signIn();
  expect((await everything()).cookie).toBeNull();
  const [first] = account.signIns();
  if (first) {
    first.endsAt = now() + 14 * DAY;
  }

  expect((await everything()).cookie).toBe(cookie);

  expect(account.signIns()[0]?.endsAt).toBeCloseTo(now() + 30 * DAY, -2);
  if (first) {
    first.endsAt = now() - 1;
  }
  expect((await everything()).status).toBe(401);
});

test('new recovery codes need the password, and end the old ones', async () => {
  const { cookie, account } = await signIn();
  const newCodes = (password: string) =>
    ask('POST', '/api/auth/recovery-codes', { password }, cookie);

  const first = (await newCodes(PASSWORD)).body.data?.recoveryCodes;
  expect(account.recoveryCodes()).toEqual(first);
  const wrong = await newCodes('madeup9999');
  expect(wrong.status).toBe(403);
  expect(wrong.body.error?.code).toBe('WRONG_PASSWORD');
  expect(account.recoveryCodes()).toEqual(first);

  const second = (await newCodes(PASSWORD)).body.data?.recoveryCodes;
  expect(second).toHaveLength(10);
  expect(second).not.toEqual(first);
  expect(account.recoveryCodes()).toEqual(second);
});

test('a title is removed only when nothing is left in it', async () => {
  const { send, account } = await signIn();
  const first = { season: 1, episode: 1, at: 1000 };
  const second = { season: 1, episode: 2, at: 1000 };
  await send(lights({ ...first, watched: true }, { ...second, watched: true }));

  await send({ ...lights({ ...first, watched: false }), remove: true });
  expect(account.titles()).toEqual(['Northern Lights']);

  const { body } = await send({ ...lights({ ...second, watched: false }), remove: true });
  expect(body.data?.items).toEqual([]);
  expect(account.titles()).toEqual([]);
});

test('it can be in trouble, and be itself again', async () => {
  const { everything, send } = await signIn();
  await send(kites({ at: 1000, watched: true }));

  trackit.trouble('database');
  expect((await everything()).status).toBe(503);
  trackit.trouble('tries');
  expect((await everything()).body.error?.code).toBe('RATE_LIMIT_EXCEEDED');
  trackit.trouble('noSync');
  expect((await fetch(`${trackit.address}/api/sync`)).status).toBe(404);
  trackit.trouble(null);

  await trackit.goDown();
  await expect(everything()).rejects.toThrow();
  await trackit.comeBack();
  expect((await everything()).body.data?.items).toHaveLength(1);
});

test('what was asked is remembered, without passwords and sign-ins', async () => {
  const { send, cookie } = await signIn();
  await send(kites({ at: 1000, watched: true }));

  expect(trackit.asked).toMatchObject([
    { method: 'POST', path: '/api/auth/login', changes: [] },
    { method: 'POST', path: '/api/sync', changes: [{ tmdbId: 101 }] },
  ]);
  const said = JSON.stringify(trackit.asked);
  expect(said).not.toContain(PASSWORD);
  expect(said).not.toContain(cookie.split('=')[1]);
});

/** What Forgaya sends the browser with, and what it keeps. */
function visit() {
  const verifier = 'made-up-words-that-are-long-enough-to-be-fine-0001';
  const sentTo = 'http://127.0.0.1:5123/signed-in';
  const page = new URL('/connect', trackit.address);
  page.search = new URLSearchParams({
    response_type: 'code',
    client_id: 'forgaya',
    redirect_uri: sentTo,
    state: 'made-up-state-0001',
    code_challenge: createHash('sha256').update(verifier).digest('base64url'),
    code_challenge_method: 'S256',
  }).toString();
  const back = async () => {
    const answer = await fetch(page, { redirect: 'manual' });
    return new URL(answer.headers.get('location') ?? '');
  };
  return { page, verifier, sentTo, back };
}

test('the browser brings a code that works once, and only for who asked', async () => {
  trackit.addAccount(EMAIL, PASSWORD);
  trackit.inBrowser(EMAIL);
  const { verifier, sentTo, back } = visit();
  const session = (code: string | null, codeVerifier: string) =>
    ask('POST', '/api/auth/app/session', { code, codeVerifier, redirectUri: sentTo });

  const address = await back();
  expect(address.origin + address.pathname).toBe(sentTo);
  expect(address.searchParams.get('state')).toBe('made-up-state-0001');
  const stolen = await session(address.searchParams.get('code'), 'someone else');
  expect([stolen.status, stolen.body.error?.code]).toEqual([403, 'FORBIDDEN']);

  const code = (await back()).searchParams.get('code');
  const { body, cookie } = await session(code, verifier);
  expect(body.data?.user).toMatchObject({ email: EMAIL, isVerified: true });
  expect((await ask('GET', '/api/sync', undefined, cookie ?? '')).status).toBe(200);
  expect((await session(code, verifier)).status).toBe(403);
});

test('the browser says when the viewer does not want it', async () => {
  trackit.inBrowser('refuses');

  expect((await visit().back()).searchParams.get('error')).toBe('access_denied');
});
