import '@/shared/text';
import { StrictMode, useState } from 'react';
import type { DataRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { AccountContext } from '@/shared/account/AccountContext';
import type { AccountStore } from '@/shared/account/accountStore';
import { LibraryContext } from '@/shared/library/LibraryContext';
import type { LibraryStore } from '@/shared/library/libraryStore';
import { PlayingContext } from '@/shared/playing/PlayingContext';
import { createPlayingStore } from '@/shared/playing/playingStore';
import { useKeyboardMark } from './useKeyboardMark';

type AppProps = {
  router: DataRouter;
  library: LibraryStore;
  account: AccountStore;
};

export function App({ router, library, account }: AppProps) {
  useKeyboardMark();
  const [playing] = useState(() => createPlayingStore(library));

  return (
    <StrictMode>
      <LibraryContext value={library}>
        <PlayingContext value={playing}>
          <AccountContext value={account}>
            <RouterProvider router={router} />
          </AccountContext>
        </PlayingContext>
      </LibraryContext>
    </StrictMode>
  );
}
