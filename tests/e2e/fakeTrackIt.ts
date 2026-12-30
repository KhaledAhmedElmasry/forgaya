import { createHash, randomBytes } from 'node:crypto';
import { createServer, type IncomingMessage, type ServerResponse } from 'node:http';
import type { AddressInfo } from 'node:net';

// What docs/trackit.md says about the calls, without the real TrackIt. A table of calls,
// which the real code of TrackIt was asked too, holds this one to it. See
// docs/development.md.

type MediaType = 'movie' | 'tv';
type Episode = { season: number; episode: number };
type Position = { seconds: number; length: number; at: number };

type Video = Partial<Episode> & {
  at: number;
  watched?: boolean;
  position?: Omit<Position, 'at'> | null;
};

export type Change = {
  tmdbId: number;
  mediaType: MediaType;
  title: string;
  posterPath: string | null;
  yearRange: string;
  videos: Video[];
  /** The title goes after that, if nothing is left in it. */
  remove?: boolean;
  /** Turns the switch of a series for new episodes. */
  notify?: boolean;
};

/** A title in an account. A test may change it. */
type Item = Omit<Change, 'videos' | 'remove' | 'notify'> & {
  /** The website tells of new episodes. */
  notify: boolean;
  addedAt: number;
  changedAt: number;
  /** The videos that are watched, by `season:episode`. A movie has one, by `''`. */
  watched: Set<string>;
  places: Map<string, Position>;
};

type SignIn = { value: string; endsAt: number };

type User = {
  email: string;
  password: string;
  isVerified: boolean;
  /** They open the account when the password is forgotten. */
  recoveryCodes: string[];
  signIns: SignIn[];
  items: Map<string, Item>;
  /** The oldest first. */
  notices: WebNotice[];
};

/** A new episode in the list of the website. */
type WebNotice = {
  _id: string;
  title: string;
  message: string;
  tmdbId: number;
  seasonNumber: number;
  episodeNumber: number;
  episodeName: string;
  read: boolean;
  createdAt: string;
};

type ItemState = 'watched' | 'currentlyWatching' | 'wantToWatch';

/** One account, for a test to look at and to change as the website would. */
export type WebAccount = ReturnType<typeof webAccount>;

/** `noSync` is a TrackIt from before these calls were there. */
type Trouble = 'database' | 'tries' | 'noSync';

type Asked = { method: string; path: string; changes: Change[] };

export type FakeTrackIt = {
  address: string;
  /** Every call, without its password and its sign-in. */
  asked: Asked[];
  /** Makes an account, as if it was made on the website. */
  addAccount: (email: string, password: string, isVerified?: boolean) => void;
  account: (email: string) => WebAccount;
  /** Who is logged in in the browser of the viewer. `refuses` presses “Not now”. */
  inBrowser: (who: string | 'refuses' | null) => void;
  /** Answers with this problem from now on, or with none. */
  trouble: (trouble: Trouble | null) => void;
  /** Nobody answers at the address any more. The accounts stay. */
  goDown: () => Promise<void>;
  comeBack: () => Promise<void>;
  stop: () => Promise<void>;
};

/** What an older TrackIt does not have. */
const NEW_CALLS = ['/api/sync', '/api/auth/recovery-codes', '/api/auth/app/session'];
const COOKIE = 'wt_session';
const DAY = 24 * 60 * 60;
const SIGN_IN_LASTS = 30 * DAY;
const RENEWED_UNDER = 15 * DAY;
const MOST_TITLES = 100;
const MOST_VIDEOS = 2000;

const now = () => Math.floor(Date.now() / 1000);

/** Starts a small web server on this computer that stands in for TrackIt. */
export async function startFakeTrackIt(): Promise<FakeTrackIt> {
  const users = new Map<string, User>();
  const asked: Asked[] = [];
  let trouble: Trouble | null = null;
  let inBrowser: string | null = null;
  const permissions = new Map<string, Permission>();

  const answer = async (request: IncomingMessage): Promise<Answer> => {
    const { method = '', url = '' } = request;
    const { pathname: path, searchParams } = new URL(url, 'http://127.0.0.1');
    const body = await bodyOf(request);
    const changes = (body as { changes?: unknown }).changes;
    asked.push({ method, path, changes: Array.isArray(changes) ? changes : [] });

    if (trouble === 'database') {
      return refusal(503, 'SERVICE_UNAVAILABLE', 'The database can not be reached.');
    }
    if (trouble === 'tries') {
      return refusal(429, 'RATE_LIMIT_EXCEEDED', 'Too many tries. Try again later.');
    }
    if (trouble === 'noSync' && NEW_CALLS.includes(path)) {
      return NOT_THERE;
    }
    const cookie = cookieOf(request);
    switch (`${method} ${path}`) {
      case 'GET /connect':
        return connect(searchParams, inBrowser, permissions);
      case 'GET /connect/done':
        return { status: 200, body: '<h1>Go back to Forgaya.</h1>' };
      case 'POST /api/auth/app/session':
        return newSession(users, permissions, body);
      case 'POST /api/auth/signup':
        return signUp(users, body);
      case 'POST /api/auth/login':
        return logIn(users, body);
      case 'POST /api/auth/logout':
        return logOut(users, cookie);
      case 'POST /api/auth/recovery-codes':
        return withUser(users, cookie, (user) => newCodes(user, body));
      case 'GET /api/sync':
        return withUser(users, cookie, everything);
      case 'POST /api/sync':
        return withUser(users, cookie, (user) => save(user, changes));
      case 'GET /api/notifications':
        return withUser(users, cookie, newestNotices);
      case 'POST /api/notifications':
        return withUser(users, cookie, (user) => readNotices(user, body));
      case 'DELETE /api/notifications':
        return withUser(users, cookie, (user) => deleteNotices(user, body));
      default:
        return NOT_THERE;
    }
  };

  const listen = async (port: number) => {
    const server = createServer(async (request, response) => {
      send(response, await answer(request));
    });
    await new Promise<void>((ready) => server.listen(port, '127.0.0.1', ready));
    return server;
  };
  let server = await listen(0);
  const { port } = server.address() as AddressInfo;
  const goDown = async () => {
    if (server.listening) {
      server.closeAllConnections();
      await new Promise((stopped) => server.close(stopped));
    }
  };

  return {
    address: `http://127.0.0.1:${port}`,
    asked,
    addAccount: (email, password, isVerified = true) => {
      const user = newUser(email, password, isVerified);
      giveCodes(user);
      users.set(email, user);
    },
    account: (email) => {
      const user = users.get(email);
      if (user === undefined) {
        throw new Error(`Nobody has the address ${email}`);
      }
      return webAccount(user);
    },
    inBrowser: (who) => {
      inBrowser = who;
    },
    trouble: (next) => {
      trouble = next;
    },
    goDown,
    comeBack: async () => {
      server = await listen(port);
    },
    stop: goDown,
  };
}

type Answer = {
  status: number;
  body: object | string;
  signIn?: SignIn | null;
  /** Where the browser goes next. */
  goTo?: string;
};

/** What a code of the browser is good for, once. */
type Permission = { email: string; sentTo: string; challenge: string };

const NOT_THERE: Answer = { status: 404, body: '<h1>This page could not be found.</h1>' };

const success = (data: object, signIn?: SignIn | null): Answer => ({
  status: 200,
  body: { success: true, data },
  signIn,
});

const refusal = (status: number, code: string, message: string): Answer => ({
  status,
  body: { success: false, error: { code, message } },
});

const invalid = (message: string) => refusal(400, 'VALIDATION_ERROR', message);

const signedOut = () => refusal(401, 'UNAUTHORIZED', 'Sign in first.');

function send(response: ServerResponse, { status, body, signIn, goTo }: Answer) {
  const isPage = typeof body === 'string';
  response.setHeader('Content-Type', isPage ? 'text/html' : 'application/json');
  if (signIn !== undefined) {
    const lasts = signIn ? signIn.endsAt - now() : 0;
    response.setHeader(
      'Set-Cookie',
      `${COOKIE}=${signIn?.value ?? ''}; Path=/; Max-Age=${lasts}; HttpOnly; SameSite=Lax`,
    );
  }
  if (goTo !== undefined) {
    response.setHeader('Location', goTo);
  }
  response.writeHead(status);
  response.end(isPage ? body : JSON.stringify(body));
}

async function bodyOf(request: IncomingMessage): Promise<object> {
  let text = '';
  for await (const part of request.setEncoding('utf8')) {
    text += part;
  }
  try {
    return JSON.parse(text) ?? {};
  } catch {
    return {};
  }
}

const cookieOf = ({ headers }: IncomingMessage) =>
  (headers.cookie ?? '')
    .split(/;\s*/)
    .find((cookie) => cookie.startsWith(`${COOKIE}=`))
    ?.slice(COOKIE.length + 1);

const newUser = (email: string, password: string, isVerified: boolean): User => ({
  ...{ email, password, isVerified },
  recoveryCodes: [],
  signIns: [],
  items: new Map(),
  notices: [],
});

function giveCodes(user: User) {
  user.recoveryCodes = Array.from({ length: 10 }, () => randomBytes(5).toString('hex'));
  return { recoveryCodes: user.recoveryCodes };
}

const newCodes = (user: User, { password }: Form) =>
  password === user.password
    ? success(giveCodes(user))
    : refusal(403, 'WRONG_PASSWORD', 'This password is not right.');

function newSignIn(user: User) {
  const signIn = {
    value: randomBytes(24).toString('hex'),
    endsAt: now() + SIGN_IN_LASTS,
  };
  user.signIns.push(signIn);
  return signIn;
}

type Form = { email?: unknown; password?: unknown };

const addressIn = ({ email }: Form) => String(email).trim().toLowerCase();
const isAddress = (email: string) => /^\S+@\S+\.\S+$/.test(email);
const NO_ADDRESS = 'Please provide a valid email address';

function problemWithPassword(password: unknown) {
  if (typeof password !== 'string' || password.length < 8) {
    return 'Password must be at least 8 characters long';
  }
  if (password.length > 128) {
    return 'Password must not exceed 128 characters';
  }
  if (!/[a-z]/i.test(password)) {
    return 'Password must contain at least one letter';
  }
  return /\d/.test(password) ? null : 'Password must contain at least one number';
}

function signUp(users: Map<string, User>, form: Form) {
  const email = addressIn(form);
  if (!isAddress(email)) {
    return invalid(NO_ADDRESS);
  }
  const problem = problemWithPassword(form.password);
  if (problem !== null) {
    return invalid(problem);
  }
  if (users.has(email)) {
    return refusal(409, 'CONFLICT', 'An account with this email address already exists.');
  }
  const user = newUser(email, String(form.password), false);
  users.set(email, user);
  return { ...success(giveCodes(user), newSignIn(user)), status: 201 };
}

function logIn(users: Map<string, User>, form: Form) {
  const email = addressIn(form);
  if (!isAddress(email)) {
    return invalid(NO_ADDRESS);
  }
  const user = users.get(email);
  return user && user.password === form.password
    ? success({}, newSignIn(user))
    : refusal(401, 'UNAUTHORIZED', 'Invalid email or password');
}

/** The page that Forgaya opens in the browser. */
function connect(
  asked: URLSearchParams,
  who: string | null,
  permissions: Map<string, Permission>,
): Answer {
  const value = (name: string) => asked.get(name) ?? '';
  const sentTo = value('redirect_uri');
  const isRight =
    value('response_type') === 'code' &&
    value('client_id') === 'forgaya' &&
    value('code_challenge_method') === 'S256' &&
    /^http:\/\/127\.0\.0\.1:\d+\/signed-in$/.test(sentTo) &&
    /^[\w-]{16,200}$/.test(value('state')) &&
    /^[\w-]{43}$/.test(value('code_challenge'));
  if (!isRight) {
    return { status: 400, body: '<h1>This link is not right.</h1>' };
  }
  if (who === null) {
    return { status: 200, body: '<h1>Log in to go on to Forgaya.</h1>' };
  }
  const back = new URL(sentTo);
  if (who === 'refuses') {
    back.searchParams.set('error', 'access_denied');
  } else {
    const code = randomBytes(24).toString('hex');
    permissions.set(code, { email: who, sentTo, challenge: value('code_challenge') });
    back.searchParams.set('code', code);
  }
  back.searchParams.set('state', value('state'));
  return { status: 302, body: '', goTo: back.href };
}

function newSession(
  users: Map<string, User>,
  permissions: Map<string, Permission>,
  body: object,
): Answer {
  const { code, codeVerifier, redirectUri } = body as Record<string, unknown>;
  const permission = permissions.get(String(code));
  permissions.delete(String(code));
  const challenge = createHash('sha256').update(String(codeVerifier)).digest('base64url');
  const user = permission && users.get(permission.email);
  if (!user || permission.sentTo !== redirectUri || permission.challenge !== challenge) {
    return refusal(403, 'FORBIDDEN', 'This link is too old. Start again in Forgaya.');
  }
  const { email, isVerified } = user;
  return success({ user: { id: `id of ${email}`, email, isVerified } }, newSignIn(user));
}

function logOut(users: Map<string, User>, value: string | undefined) {
  for (const user of users.values()) {
    user.signIns = user.signIns.filter((signIn) => signIn.value !== value);
  }
  return success({}, null);
}

function withUser(
  users: Map<string, User>,
  value: string | undefined,
  act: (user: User) => Answer,
): Answer {
  for (const user of users.values()) {
    const signIn = user.signIns.find((one) => one.value === value);
    if (signIn && signIn.endsAt > now()) {
      const isRenewed = signIn.endsAt - now() < RENEWED_UNDER;
      if (isRenewed) {
        signIn.endsAt = now() + SIGN_IN_LASTS;
      }
      return { ...act(user), ...(isRenewed ? { signIn } : {}) };
    }
  }
  return signedOut();
}

const everything = ({ email, isVerified, items }: User) =>
  success({
    user: { email, isVerified },
    canRemove: true,
    canNotify: true,
    items: [...items.values()].map(itemForApp),
  });

const idOf = (mediaType: MediaType, tmdbId: number) => `${mediaType} ${tmdbId}`;

const videoId = ({ season, episode }: Partial<Episode>) =>
  season === undefined ? '' : `${season}:${episode}`;

function episodeOf(id: string): Partial<Episode> {
  const [season, episode] = id.split(':').map(Number);
  return id === '' ? {} : { season, episode };
}

function itemForApp(item: Item) {
  const { tmdbId, mediaType, addedAt, changedAt, watched, places, notify, title } = item;
  const seasons = new Map<number, number[]>();
  for (const id of watched) {
    const { season, episode } = episodeOf(id);
    if (season !== undefined && episode !== undefined) {
      seasons.set(season, [...(seasons.get(season) ?? []), episode]);
    }
  }
  return {
    tmdbId,
    mediaType,
    addedAt,
    changedAt,
    watched: watched.has(''),
    watchedEpisodes: [...seasons]
      .sort(([one], [other]) => one - other)
      .map(([season, episodes]) => ({ season, ranges: rangesOf(episodes) })),
    positions: [...places].map(([id, place]) => ({ ...episodeOf(id), ...place })),
    ...(mediaType === 'tv' ? { notify, title } : {}),
  };
}

/** `[1, 2, 3, 5]` becomes `[[1, 3], [5, 5]]`. */
function rangesOf(numbers: number[]) {
  const ranges: [number, number][] = [];
  for (const number of numbers.toSorted((one, other) => one - other)) {
    const last = ranges.at(-1);
    if (last && last[1] === number - 1) {
      last[1] = number;
    } else {
      ranges.push([number, number]);
    }
  }
  return ranges;
}

function save(user: User, changes: unknown): Answer {
  if (!Array.isArray(changes) || changes.length > MOST_TITLES) {
    return invalid(`Send at most ${MOST_TITLES} titles.`);
  }
  const strange = changes.find((change) => !isChange(change));
  if (strange !== undefined) {
    return invalid(`This makes no sense: ${JSON.stringify(strange)}`);
  }
  const known = changes as Change[];
  if (known.reduce((sum, { videos }) => sum + videos.length, 0) > MOST_VIDEOS) {
    return invalid(`Send at most ${MOST_VIDEOS} videos.`);
  }

  // A title can be in it twice, and is given back once.
  const saved = new Set(known.map((change) => saveTitle(user, change)));
  const items = [...saved].filter((item) => item !== null);
  return success({ items: items.map(itemForApp) });
}

const isWhole = (value: unknown, least: number) =>
  Number.isSafeInteger(value) && (value as number) >= least;
const isText = (value: unknown, least: number, most: number) =>
  typeof value === 'string' && value.length <= most && value.trim().length >= least;

function isChange(value: unknown): value is Change {
  const change = (value ?? {}) as Partial<Change>;
  const { tmdbId, mediaType, title, posterPath, yearRange, videos, remove, notify } =
    change;
  return (
    isWhole(tmdbId, 1) &&
    (mediaType === 'movie' || mediaType === 'tv') &&
    isText(title, 1, 500) &&
    (posterPath == null || isText(posterPath, 0, 200)) &&
    (yearRange === undefined || isText(yearRange, 0, 50)) &&
    (remove === undefined || typeof remove === 'boolean') &&
    Array.isArray(videos) &&
    (videos.length >= 1 || notify !== undefined) &&
    (notify === undefined || (typeof notify === 'boolean' && mediaType === 'tv')) &&
    (mediaType === 'tv' || videos.length === 1) &&
    videos.every((video) => isVideo(video, mediaType))
  );
}

function isVideo(value: unknown, mediaType: MediaType) {
  const { season, episode, at, watched, position } = (value ?? {}) as Partial<Video>;
  const isPlaced =
    mediaType === 'movie'
      ? season === undefined && episode === undefined
      : isWhole(season, 0) && isWhole(episode, 0);
  return (
    isPlaced &&
    isWhole(at, 0) &&
    (watched === undefined || typeof watched === 'boolean') &&
    (position == null || (isWhole(position.seconds, 0) && isWhole(position.length, 1)))
  );
}

function saveTitle(
  user: User,
  { videos, remove, notify, ...title }: Change,
): Item | null {
  const id = idOf(title.mediaType, title.tmdbId);
  const item = user.items.get(id) ?? newItem(title);
  const before = JSON.stringify(itemForApp(item));
  item.notify = notify ?? item.notify;
  for (const video of videos) {
    saveVideo(item, video);
  }
  const isEmpty = item.watched.size + item.places.size === 0;
  if (isEmpty && (remove || !user.items.has(id))) {
    user.items.delete(id);
    return null;
  }
  if (JSON.stringify(itemForApp(item)) !== before) {
    item.changedAt = now();
  }
  user.items.set(id, item);
  return item;
}

const newItem = (title: Omit<Change, 'videos' | 'remove' | 'notify'>): Item => ({
  ...title,
  notify: title.mediaType === 'tv',
  addedAt: now(),
  changedAt: now(),
  watched: new Set(),
  places: new Map(),
});

function saveVideo({ watched, places }: Item, video: Video) {
  const id = videoId(video);
  const isNewMark = video.watched === true && !watched.has(id);
  if (video.watched === true) {
    watched.add(id);
  } else if (video.watched === false) {
    watched.delete(id);
  }

  const isOlder = (places.get(id)?.at ?? 0) > video.at;
  if (video.position === undefined ? isNewMark : video.position === null && !isOlder) {
    places.delete(id);
  } else if (video.position && !isOlder) {
    const { seconds, length } = video.position;
    places.set(id, { seconds, length, at: video.at });
  }
}

/** The real TrackIt knows how many episodes a series has, and this one does not. */
function stateOf({ mediaType, watched, places }: Item): ItemState {
  if (mediaType === 'movie' && watched.has('')) {
    return 'watched';
  }
  const hasEpisode = [...watched].some((id) => id !== '' && !id.startsWith('0:'));
  const isStarted = [...places.keys()].some((id) => !watched.has(id));
  return hasEpisode || isStarted ? 'currentlyWatching' : 'wantToWatch';
}

const newestNotices = ({ notices }: User) =>
  success({
    unreadCount: notices.filter(({ read }) => !read).length,
    notifications: notices.toReversed().slice(0, 50),
  });

function readNotices({ notices }: User, { id }: { id?: unknown }) {
  for (const notice of notices) {
    notice.read ||= id === undefined || id === notice._id;
  }
  return success({});
}

function deleteNotices(user: User, { ids, all }: { ids?: unknown; all?: unknown }) {
  const isMeant = ({ _id }: WebNotice) =>
    all === true || (Array.isArray(ids) && ids.includes(_id));
  user.notices = user.notices.filter((notice) => !isMeant(notice));
  return success({});
}

function webAccount(user: User) {
  const find = (mediaType: MediaType, tmdbId: number) =>
    user.items.get(idOf(mediaType, tmdbId));

  return {
    /** The names of the titles in the account. */
    titles: () => [...user.items.values()].map(({ title }) => title),
    find,
    state: (mediaType: MediaType, tmdbId: number) => {
      const item = find(mediaType, tmdbId);
      return item && stateOf(item);
    },
    isWatched: (mediaType: MediaType, tmdbId: number, episode: Partial<Episode> = {}) =>
      find(mediaType, tmdbId)?.watched.has(videoId(episode)) ?? false,
    /** The minute of a video, or `undefined` if there is none. */
    place: (mediaType: MediaType, tmdbId: number, episode: Partial<Episode> = {}) =>
      find(mediaType, tmdbId)?.places.get(videoId(episode)),

    /** The viewer marks a video on the website. The title is added if it is new. */
    setWatched: (
      title: Pick<Change, 'mediaType' | 'tmdbId'> & { title?: string },
      watched: boolean,
      episode: Partial<Episode> = {},
    ) => {
      const id = idOf(title.mediaType, title.tmdbId);
      const item =
        user.items.get(id) ??
        newItem({ title: id, posterPath: null, yearRange: '', ...title });
      saveVideo(item, { ...episode, at: now(), watched });
      item.changedAt = now();
      user.items.set(id, item);
    },
    remove: (mediaType: MediaType, tmdbId: number) => {
      user.items.delete(idOf(mediaType, tmdbId));
    },
    /** The website finds that an episode came out, some minutes ago. */
    newEpisode: (
      tmdbId: number,
      title: string,
      { season, episode }: Episode,
      { name = 'Quiet Water', minutesAgo = 0, read = false } = {},
    ) => {
      user.notices.push({
        _id: randomBytes(12).toString('hex'),
        title: `New Episode: ${title}`,
        message: `Season ${season}, Episode ${episode} "${name}" is now available.`,
        tmdbId,
        seasonNumber: season,
        episodeNumber: episode,
        episodeName: name,
        read,
        createdAt: new Date(Date.now() - minutesAgo * 60_000).toISOString(),
      });
    },
    unread: () => user.notices.filter(({ read }) => !read).length,
    notices: () => user.notices.length,
    readAll: () => readNotices(user, {}),
    isTold: (tmdbId: number) => find('tv', tmdbId)?.notify,
    tell: (tmdbId: number, notify: boolean) => {
      const item = find('tv', tmdbId);
      if (item !== undefined) {
        item.notify = notify;
      }
    },
    recoveryCodes: () => user.recoveryCodes,
    confirmEmail: () => {
      user.isVerified = true;
    },

    /** The sign-ins that are open, for a test to make one older. */
    signIns: () => user.signIns,
    /** As when the viewer signs out everywhere. */
    endSignIns: () => {
      user.signIns = [];
    },
  };
}
