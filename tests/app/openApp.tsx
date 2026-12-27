import { render } from '@testing-library/react';
import { App } from '@/app/App';
import { createAppRouter } from '@/app/router';

/** Opens the whole app, as main.tsx does, at the given address. */
export function openApp(address = '') {
  window.location.hash = address;
  render(<App router={createAppRouter()} />);
}
