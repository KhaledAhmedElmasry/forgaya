import '@/shared/text';
import { StrictMode, useState } from 'react';
import type { DataRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';
import { AccountContext } from '@/shared/account/AccountContext';
import type { AccountStore } from '@/shared/account/accountStore';
import { LibraryContext } from '@/shared/library/LibraryContext';
import type { LibraryStore } from '@/shared/library/libraryStore';
import { NewsContext } from '@/shared/news/NewsContext';
import { PlayingContext } from '@/shared/playing/PlayingContext';
import { createPlayingStore } from '@/shared/playing/playingStore';
import { UpdatesContext } from '@/shared/updates/UpdatesContext';
import type { UpdatesStore } from '@/shared/updates/updatesStore';
import { useKeyboardMark } from './useKeyboardMark';

type AppProps = {
  router: DataRouter;
  library: LibraryStore;
  account: AccountStore;
  updates: UpdatesStore;
};

export function App({ router, library, account, updates }: AppProps) {
  useKeyboardMark();
  const [playing] = useState(() => createPlayingStore(library));

  return (
    <StrictMode>
      <LibraryContext value={library}>
        <PlayingContext value={playing}>
          <AccountContext value={account}>
            <NewsContext value={account.news}>
              <UpdatesContext value={updates}>
                <RouterProvider router={router} />
              </UpdatesContext>
            </NewsContext>
          </AccountContext>
        </PlayingContext>
      </LibraryContext>
    </StrictMode>
  );
}
