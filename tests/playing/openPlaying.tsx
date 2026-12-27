import { render } from '@testing-library/react';
import { type ReactNode, StrictMode } from 'react';
import '@/shared/text';
import type { Library, Movie } from '@/shared/bridge/library';
import { LibraryContext, useSavedLibrary } from '@/shared/library/LibraryContext';
import { createLibraryStore } from '@/shared/library/libraryStore';
import { moviesOf } from '@/shared/library/titles';
import { PlayingContext } from '@/shared/playing/PlayingContext';
import { createPlayingStore } from '@/shared/playing/playingStore';
import { NOTHING_NEW, rustAnswers } from '../setup/rust';
import { madeUpVlc } from '../setup/vlc';

function Movies({ show }: { show: (movie: Movie) => ReactNode }) {
  const library = useSavedLibrary();

  return moviesOf(library?.movies ?? []).map((movie) => (
    <div key={movie.path}>{show(movie)}</div>
  ));
}

/**
 * Shows something for each movie of the library, as a page does. Rust saves what the
 * test says it saves.
 */
export async function openWithMovies(
  first: Library,
  show: (movie: Movie) => ReactNode,
  setWatched: (args: unknown) => unknown = () => undefined,
) {
  const rust = { saved: first };
  const vlc = madeUpVlc();
  const asked = rustAnswers({
    library: () => rust.saved,
    check_library: () => NOTHING_NEW,
    play_video: vlc.play_video,
    set_watched: setWatched,
  });
  const library = createLibraryStore();
  await library.open();
  const playing = createPlayingStore(library);

  render(
    <StrictMode>
      <LibraryContext value={library}>
        <PlayingContext value={playing}>
          <Movies show={show} />
        </PlayingContext>
      </LibraryContext>
    </StrictMode>,
  );
  return { rust, vlc, asked, library, playing };
}
