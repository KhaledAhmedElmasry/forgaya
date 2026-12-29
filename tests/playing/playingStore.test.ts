import { afterEach, expect, test, vi } from 'vitest';
import type { Library, Movie, Position, Watch } from '@/shared/bridge/library';
import type { VideoKey } from '@/shared/bridge/playing';
import { createLibraryStore } from '@/shared/library/libraryStore';
import { moviesOf } from '@/shared/library/titles';
import { createPlayingStore } from '@/shared/playing/playingStore';
import {
  episode,
  madeUpLibrary,
  movie,
  NOTHING_NEW,
  rustAnswers,
  series,
  set,
  UNTOUCHED,
} from '../setup/rust';
import { madeUpVlc } from '../setup/vlc';

const FERRY = movie('The Long Ferry', 2019);
const BOATS = movie('Paper Boats', 2011);
const TIDE = series(
  'Tide',
  2013,
  [{ number: 1, zips: 0, episodes: [episode(1), episode(2)] }],
  { next: { season: 1, episode: 1 } },
);
const ferry: VideoKey = { title: FERRY.key, episode: null };
const boats: VideoKey = { title: BOATS.key, episode: null };
const tide = (number: number): VideoKey => ({
  title: TIDE.key,
  episode: { season: 1, episode: number },
});

const play = (video: VideoKey) => ({ video, version: null, fromStart: false });
const at = (seconds: number, length = 6000) => ({
  kind: 'at' as const,
  position: { seconds, length },
});
const closed = { kind: 'closed' as const, isFinished: false, next: null };
const stoppedAt = (position: Position): Watch => ({
  ...UNTOUCHED,
  position,
  changedAt: 50,
});

const shelf = (parts: Partial<Library> = {}) =>
  madeUpLibrary({ movies: [{ movie: FERRY }, set('Boats', [BOATS])], ...parts });
const withFerry = (watch: Watch) =>
  shelf({ movies: [{ movie: { ...FERRY, watch } }, set('Boats', [BOATS])] });

/** Both stores, on a Rust whose saved library the test can change. */
async function open(first = shelf({ series: [TIDE] })) {
  const rust = {
    saved: first,
    library: (): unknown => rust.saved,
    set_watched: (_args: unknown): unknown => undefined,
    put_away: (_args: unknown): unknown => undefined,
  };
  const vlc = madeUpVlc();
  const asked = rustAnswers({
    library: () => rust.library(),
    check_library: () => NOTHING_NEW,
    play_video: vlc.play_video,
    set_watched: (args) => rust.set_watched(args),
    put_away: (args) => rust.put_away(args),
  });
  const library = createLibraryStore();
  await library.open();
  const playing = createPlayingStore(library);

  const shown = () => {
    const state = library.getState().library;
    if (!state) {
      throw new Error('There is no library');
    }
    return state;
  };
  const watchOf = ({ key }: Movie) =>
    moviesOf(shown().movies).find((movie) => movie.key.name === key.name)?.watch;
  return {
    rust,
    vlc,
    library,
    playing,
    shown,
    watchOf,
    openVideo: () => playing.getState().open?.video ?? null,
    loads: () => asked.filter(({ command }) => command === 'library').length,
  };
}

/** Lets every answer that is on its way arrive. */
const settle = () => vi.waitFor(() => new Promise((done) => setTimeout(done)));

afterEach(() => {
  vi.useRealTimers();
});

test('a video is open from the moment it is asked for until VLC closes', async () => {
  const { vlc, playing, openVideo } = await open();

  playing.play(play(ferry));
  expect(playing.getState().open).toMatchObject({
    video: ferry,
    title: 'The Long Ferry',
    position: null,
  });
  vlc.last().opens();
  vlc.last().says(at(60));
  expect(playing.getState().open?.position).toEqual({ seconds: 60, length: 6000 });

  vlc.last().says(closed);
  expect(openVideo()).toBeNull();
});

test('the same video is not opened twice', async () => {
  const { vlc, playing } = await open();

  playing.play(play(ferry));
  playing.play(play(ferry));

  expect(vlc.plays).toHaveLength(1);
});

// Rust works on several questions at once, so the last one pressed could open first.
test('the next video is only asked for when the one before it has opened', async () => {
  const { vlc, playing, openVideo } = await open();

  playing.play(play(ferry));
  const [first] = vlc.plays;
  playing.play(play(boats));
  playing.play(play(tide(1)));
  expect(vlc.plays).toHaveLength(1);
  expect(openVideo()).toEqual(tide(1));

  first?.opens();
  await vi.waitFor(() => expect(vlc.plays).toHaveLength(2));
  // One that can not be played does not hold up the others.
  vlc.last().refuses({ kind: 'videoMissing', path: 'Paper Boats.mkv' });
  await vi.waitFor(() => expect(vlc.plays).toHaveLength(3));
  vlc.last().opens();
  await settle();

  expect(openVideo()).toEqual(tide(1));
});

test('the library follows VLC each minute, without loading it again', async () => {
  const { vlc, playing, shown, watchOf, loads } = await open();
  const before = shown();
  const loadsBefore = loads();
  playing.play(play(ferry));
  vlc.last().opens();

  vlc.last().says(at(5));
  expect(watchOf(FERRY)?.position?.seconds).toBe(5);
  expect(watchOf(FERRY)?.changedAt).toBeGreaterThan(1_700_000_000);

  const afterFirst = shown();
  vlc.last().says(at(10));
  vlc.last().says(at(64));
  expect(shown()).toBe(afterFirst);

  vlc.last().says(at(65));
  expect(watchOf(FERRY)?.position?.seconds).toBe(65);
  // Going back in the video counts too.
  vlc.last().says(at(2));
  expect(watchOf(FERRY)?.position?.seconds).toBe(2);

  await settle();
  expect(loads()).toBe(loadsBefore);
  // What did not change is still the same, so its card is not drawn again.
  expect(shown().movies[1]).toBe(before.movies[1]);
  expect(shown().series).toBe(before.series);
});

test('an episode that plays is the one that Continue names', async () => {
  const { vlc, playing, shown } = await open();

  playing.play(play(tide(2)));
  vlc.last().says(at(5));

  expect(shown().series[0]?.next).toEqual({ season: 1, episode: 2 });
  expect(shown().series[0]?.seasons[0]?.episodes[1]?.watch.position?.seconds).toBe(5);
  expect(shown().series[0]?.seasons[0]?.episodes[0]).toBe(TIDE.seasons[0]?.episodes[0]);
});

test('when VLC closes, the library shows what Rust saved', async () => {
  const { rust, vlc, playing, watchOf } = await open();
  playing.play(play(ferry));
  vlc.last().opens();
  vlc.last().says(at(5900));

  rust.saved = withFerry({ ...UNTOUCHED, watched: true, changedAt: 100 });
  vlc.last().says({ kind: 'closed', isFinished: true, next: null });

  await vi.waitFor(() =>
    expect(watchOf(FERRY)).toEqual({ ...UNTOUCHED, watched: true, changedAt: 100 }),
  );
});

test('the next episode waits after a finished one, until it is played or closed', async () => {
  const { vlc, playing } = await open();
  const finished = {
    kind: 'closed' as const,
    isFinished: true,
    next: { season: 1, episode: 2 },
  };

  playing.play(play(tide(1)));
  vlc.last().opens();
  vlc.last().says(finished);
  expect(playing.getState().next).toEqual(tide(2));
  expect(vlc.plays).toHaveLength(1);
  playing.closeNext();
  expect(playing.getState().next).toBeNull();

  playing.play(play(tide(1)));
  vlc.last().says(finished);
  playing.play(play(tide(2)));
  expect(playing.getState().next).toBeNull();
});

test('nothing waits after a video that was not finished, or was the last', async () => {
  const { vlc, playing } = await open();

  playing.play(play(tide(1)));
  vlc.last().says({ ...closed, next: { season: 1, episode: 2 } });
  expect(playing.getState().next).toBeNull();

  playing.play(play(tide(2)));
  vlc.last().says({ ...closed, isFinished: true });
  expect(playing.getState().next).toBeNull();
});

test('late events of the first video do not touch the second', async () => {
  const { rust, vlc, playing, openVideo, watchOf } = await open();
  playing.play(play(ferry));
  const first = vlc.last();
  first.opens();
  first.says(at(600));
  await settle();

  playing.play(play(boats));
  const second = vlc.last();
  first.says(at(605));
  expect(playing.getState().open).toMatchObject({ video: boats, position: null });
  rust.saved = withFerry(stoppedAt({ seconds: 605, length: 6000 }));
  first.says({ kind: 'closed', isFinished: true, next: { season: 1, episode: 2 } });
  second.opens();
  second.says(at(30));
  await settle();

  expect(openVideo()).toEqual(boats);
  expect(playing.getState()).toMatchObject({ next: null, problem: null });
  expect(watchOf(FERRY)).toEqual(stoppedAt({ seconds: 605, length: 6000 }));

  first.says(at(610));
  first.says({ kind: 'failed', problem: { kind: 'vlcFailed', details: 'gone' } });
  expect(playing.getState()).toMatchObject({
    open: { video: boats, position: { seconds: 30 } },
    problem: null,
  });
  expect(watchOf(FERRY)?.position?.seconds).toBe(605);
});

test('a second video ends the first, even when the first never says so', async () => {
  const { rust, vlc, playing, openVideo, watchOf } = await open();
  playing.play(play(ferry));
  vlc.last().opens();
  vlc.last().says(at(600));
  await settle();

  playing.play(play(boats));
  rust.saved = withFerry(stoppedAt({ seconds: 604, length: 6000 }));
  vlc.last().opens();
  await vi.waitFor(() => expect(watchOf(FERRY)?.position?.seconds).toBe(604));

  vlc.last().says(closed);
  expect(openVideo()).toBeNull();
});

test('when the second can not open, the first goes on', async () => {
  const { vlc, playing, openVideo } = await open();
  playing.play(play(ferry));
  const first = vlc.last();
  first.opens();
  first.says(at(600));
  await settle();

  playing.play(play(boats));
  vlc.last().refuses({ kind: 'videoMissing', path: 'D:\\Paper Boats.mkv' });

  await vi.waitFor(() =>
    expect(playing.getState().problem).toEqual({
      kind: 'videoMissing',
      path: 'D:\\Paper Boats.mkv',
    }),
  );
  expect(openVideo()).toEqual(ferry);
  first.says(at(605));
  expect(playing.getState().open?.position?.seconds).toBe(605);
});

test('what went wrong is kept until it is closed or a video is played', async () => {
  const { vlc, playing, openVideo } = await open();
  playing.play(play(ferry));
  vlc.last().refuses({ kind: 'vlcMissing' });
  await vi.waitFor(() =>
    expect(playing.getState().problem).toEqual({ kind: 'vlcMissing' }),
  );
  expect(openVideo()).toBeNull();
  playing.closeProblem();
  expect(playing.getState().problem).toBeNull();

  playing.play(play(ferry));
  vlc.last().opens();
  vlc.last().says({ kind: 'failed', problem: { kind: 'vlcFailed', details: 'gone' } });
  expect(openVideo()).toBeNull();
  expect(playing.getState().problem).toEqual({ kind: 'vlcFailed', details: 'gone' });

  playing.play(play(ferry));
  expect(playing.getState().problem).toBeNull();
});

test('a video without a length is open, and has no minutes', async () => {
  const { vlc, playing, watchOf } = await open();

  playing.play(play(ferry));
  vlc.last().opens();
  vlc.last().says({ kind: 'noLength' });

  expect(playing.getState().open).toMatchObject({ hasNoLength: true, position: null });
  expect(watchOf(FERRY)).toEqual(UNTOUCHED);
});

test('a video that nothing is heard of stops counting as open, until it speaks', async () => {
  const { rust, vlc, playing, openVideo, watchOf } = await open();
  vi.useFakeTimers();
  playing.play(play(ferry));
  vlc.last().opens();
  vlc.last().says(at(600));
  await vi.advanceTimersByTimeAsync(50_000);
  expect(openVideo()).toEqual(ferry);
  vlc.last().says(at(650));
  await vi.advanceTimersByTimeAsync(50_000);
  expect(openVideo()).toEqual(ferry);

  rust.saved = withFerry(stoppedAt({ seconds: 640, length: 6000 }));
  await vi.advanceTimersByTimeAsync(11_000);
  expect(openVideo()).toBeNull();
  expect(watchOf(FERRY)?.position?.seconds).toBe(640);

  vlc.last().says(at(655));
  expect(openVideo()).toEqual(ferry);
  expect(watchOf(FERRY)?.position?.seconds).toBe(655);
});

test('a video that speaks again while the library loads keeps its new place', async () => {
  const { rust, vlc, playing, watchOf } = await open();
  vi.useFakeTimers();
  playing.play(play(ferry));
  vlc.last().opens();
  vlc.last().says(at(600));
  rust.saved = withFerry(stoppedAt({ seconds: 600, length: 6000 }));

  vi.advanceTimersByTime(60_000);
  vlc.last().says(at(700));
  await vi.advanceTimersByTimeAsync(10);

  expect(watchOf(FERRY)?.position?.seconds).toBe(700);
});

test('a video without a length may be silent', async () => {
  const { vlc, playing, openVideo } = await open();
  vi.useFakeTimers();
  playing.play(play(ferry));
  vlc.last().says({ kind: 'noLength' });

  await vi.advanceTimersByTimeAsync(3_600_000);

  expect(openVideo()).toEqual(ferry);
});

test('a title that leaves the library while it plays does no harm', async () => {
  const { rust, vlc, library, playing, openVideo, shown } = await open();
  playing.play(play(ferry));
  vlc.last().opens();
  vlc.last().says(at(600));

  rust.saved = madeUpLibrary();
  await library.reload();
  vlc.last().says(at(700));
  expect(shown()).toEqual(madeUpLibrary());
  expect(playing.getState().open).toMatchObject({ title: 'The Long Ferry' });

  vlc.last().says(closed);
  expect(openVideo()).toBeNull();
});

test('a library that is loaded while a video plays keeps its minutes', async () => {
  const { rust, vlc, library, playing, watchOf } = await open();
  playing.play(play(ferry));
  vlc.last().says(at(600));

  rust.saved = shelf();
  await library.reload();

  expect(watchOf(FERRY)?.position?.seconds).toBe(600);
});

test('a mark shows before it is saved, and stays', async () => {
  const { rust, playing, watchOf, shown } = await open();
  const before = shown();
  let save = () => {};
  const args: unknown[] = [];
  rust.set_watched = (asked) => {
    args.push(asked);
    return new Promise<void>((resolve) => {
      save = resolve;
    });
  };

  const isSaved = playing.mark([ferry], true);
  expect(watchOf(FERRY)?.watched).toBe(true);
  expect(shown().movies[1]).toBe(before.movies[1]);
  await vi.waitFor(() => expect(args).toEqual([{ videos: [ferry], watched: true }]));

  const saved = { ...UNTOUCHED, watched: true, changedAt: 100 };
  rust.saved = withFerry(saved);
  save();
  await isSaved;
  expect(watchOf(FERRY)).toEqual(saved);
});

test('many episodes are marked at once', async () => {
  const { playing, shown } = await open();

  playing.mark([tide(1), tide(2)], true);

  const episodes = shown().series[0]?.seasons[0]?.episodes;
  expect(episodes?.map(({ watch }) => watch.watched)).toEqual([true, true]);
});

test('a mark that can not be saved goes back, and says why', async () => {
  const { rust, playing, watchOf } = await open();
  rust.set_watched = () => {
    throw { kind: 'savedDataUnusable', details: 'the disk is full' };
  };

  await playing.mark([ferry], true);

  expect(watchOf(FERRY)?.watched).toBe(false);
  expect(playing.getState().problem).toEqual({
    kind: 'savedDataUnusable',
    details: 'the disk is full',
  });
});

test('marks are saved one after the other, so the last one counts', async () => {
  const { rust, playing, watchOf } = await open();
  const saves: { watched: boolean; finish: () => void }[] = [];
  rust.set_watched = (args) =>
    new Promise<void>((resolve) => {
      const { watched } = args as { watched: boolean };
      const finish = () => {
        rust.saved = withFerry({ ...UNTOUCHED, watched });
        resolve();
      };
      saves.push({ watched, finish });
    });

  playing.mark([ferry], true);
  const last = playing.mark([ferry], false);
  expect(watchOf(FERRY)?.watched).toBe(false);
  await settle();
  expect(saves.map(({ watched }) => watched)).toEqual([true]);

  saves[0]?.finish();
  await vi.waitFor(() => expect(saves).toHaveLength(2));
  expect(watchOf(FERRY)?.watched).toBe(false);
  saves[1]?.finish();
  await last;
  expect(watchOf(FERRY)?.watched).toBe(false);
});

test('marking by hand while VLC closes keeps the mark', async () => {
  const { rust, vlc, playing, watchOf } = await open();
  playing.play(play(ferry));
  vlc.last().opens();
  vlc.last().says(at(600));
  let save = () => {};
  rust.set_watched = () =>
    new Promise<void>((resolve) => {
      save = () => {
        rust.saved = withFerry({ ...UNTOUCHED, watched: true, changedAt: 200 });
        resolve();
      };
    });

  const isSaved = playing.mark([ferry], true);
  rust.saved = withFerry(stoppedAt({ seconds: 600, length: 6000 }));
  vlc.last().says(closed);
  await settle();
  expect(watchOf(FERRY)).toMatchObject({ watched: true, position: null });

  save();
  await isSaved;
  expect(watchOf(FERRY)).toEqual({ ...UNTOUCHED, watched: true, changedAt: 200 });
});

test('a library that can not be loaded after a video is said, and can be closed', async () => {
  const { rust, vlc, library, playing } = await open();
  const saved = rust.saved;
  playing.play(play(ferry));
  vlc.last().opens();
  rust.library = () => {
    throw { kind: 'savedDataUnusable', details: 'it is locked' };
  };

  vlc.last().says(closed);
  await vi.waitFor(() =>
    expect(playing.getState().problem).toMatchObject({ kind: 'savedDataUnusable' }),
  );

  // The folders have nothing to do with it, so no page says that a scan failed.
  expect(library.getState()).toMatchObject({ library: saved, scan: { state: 'done' } });
  playing.closeProblem();
  expect(playing.getState().problem).toBeNull();
});

test('why a video failed is not hidden by what goes wrong after it', async () => {
  const { rust, vlc, playing } = await open();
  playing.play(play(ferry));
  vlc.last().opens();
  rust.library = () => {
    throw { kind: 'savedDataUnusable', details: 'it is locked' };
  };

  vlc.last().says({ kind: 'failed', problem: { kind: 'vlcMissing' } });
  await settle();

  expect(playing.getState().problem).toEqual({ kind: 'vlcMissing' });
});

test('a video that is marked while it plays shows as watched until VLC closes', async () => {
  const { rust, vlc, playing, watchOf, openVideo } = await open();
  playing.play(play(ferry));
  vlc.last().opens();
  vlc.last().says(at(600));
  expect(watchOf(FERRY)?.position?.seconds).toBe(600);

  rust.saved = withFerry({ ...UNTOUCHED, watched: true, changedAt: 90 });
  await playing.mark([ferry], true);
  vlc.last().says(at(700));

  expect(watchOf(FERRY)).toMatchObject({ watched: true, position: null });
  expect(openVideo()).toEqual(ferry);

  // Without the mark, its minutes count again.
  rust.saved = withFerry({ ...UNTOUCHED, changedAt: 95 });
  await playing.mark([ferry], false);
  vlc.last().says(at(705));
  expect(watchOf(FERRY)).toMatchObject({ watched: false, position: { seconds: 705 } });
});

test('a mark that fails while the video plays leaves its minutes', async () => {
  const { rust, vlc, playing, watchOf } = await open();
  rust.set_watched = () => {
    throw { kind: 'savedDataUnusable', details: 'the disk is full' };
  };
  playing.play(play(ferry));
  vlc.last().opens();
  vlc.last().says(at(600));

  await playing.mark([ferry], true);
  vlc.last().says(at(605));

  expect(watchOf(FERRY)).toMatchObject({ watched: false, position: { seconds: 605 } });
});

test('a title is taken out at once, and comes back if that can not be saved', async () => {
  const { rust, playing, shown } = await open(withFerry(stoppedAt(at(60).position)));
  const isPutAway = () => moviesOf(shown().movies)[0]?.isPutAway;
  rust.put_away = () => {
    throw { kind: 'savedDataUnusable', details: 'the disk is full' };
  };

  const saving = playing.putAway(FERRY.key);
  expect(isPutAway()).toBe(true);
  await saving;

  expect(isPutAway()).toBe(false);
  expect(playing.getState().problem).toMatchObject({ kind: 'savedDataUnusable' });
});

test('a title that was taken out is there again as soon as it plays', async () => {
  const putAway = { ...FERRY, isPutAway: true };
  const { vlc, playing, shown } = await open(
    shelf({ movies: [{ movie: putAway }], series: [{ ...TIDE, isPutAway: true }] }),
  );

  playing.play(play(ferry));
  vlc.last().opens();
  vlc.last().says(at(60));
  expect(moviesOf(shown().movies)[0]?.isPutAway).toBe(false);
  expect(shown().series[0]?.isPutAway).toBe(true);
});
