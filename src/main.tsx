import './styles/base.css';
import { createRoot } from 'react-dom/client';
import { App } from './app/App';
import { createAppRouter } from './app/router';
import { createAccountStore } from './shared/account/accountStore';
import { createLibraryStore } from './shared/library/libraryStore';

const root = document.getElementById('root');

if (root === null) {
  throw new Error('index.html has no #root to show the app in');
}

const library = createLibraryStore();
library.open();
const account = createAccountStore(library);
account.open();

createRoot(root).render(
  <App router={createAppRouter()} library={library} account={account} />,
);
