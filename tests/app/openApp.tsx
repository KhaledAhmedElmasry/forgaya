import { render } from '@testing-library/react';
import { App } from '@/app/App';
import { createAppRouter } from '@/app/router';
import { createAccountStore } from '@/shared/account/accountStore';
import { createLibraryStore } from '@/shared/library/libraryStore';
import { createUpdatesStore } from '@/shared/updates/updatesStore';

/** Opens the whole app, as main.tsx does, at the given address. */
export function openApp(address = '') {
  window.location.hash = address;
  const library = createLibraryStore();
  library.open();
  const updates = createUpdatesStore();
  const account = createAccountStore(library, updates);
  account.open();
  updates.open();
  render(
    <App
      router={createAppRouter()}
      library={library}
      account={account}
      updates={updates}
    />,
  );
}
