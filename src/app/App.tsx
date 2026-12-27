import '@/shared/text';
import { StrictMode, useState } from 'react';
import type { DataRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { LibraryContext } from '@/shared/library/LibraryContext';
import type { LibraryStore } from '@/shared/library/libraryStore';
import { PlayingContext } from '@/shared/playing/PlayingContext';
import { createPlayingStore } from '@/shared/playing/playingStore';
import { useKeyboardMark } from './useKeyboardMark';

type AppProps = {
  router: DataRouter;
  library: LibraryStore;
};

export function App({ router, library }: AppProps) {
  useKeyboardMark();
  const [playing] = useState(() => createPlayingStore(library));

  return (
    <StrictMode>
      <LibraryContext value={library}>
        <PlayingContext value={playing}>
          <RouterProvider router={router} />
        </PlayingContext>
      </LibraryContext>
    </StrictMode>
  );
}
