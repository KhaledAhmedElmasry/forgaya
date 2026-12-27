import '@/shared/text';
import { StrictMode } from 'react';
import type { DataRouter } from 'react-router';
import { RouterProvider } from 'react-router/dom';

type AppProps = {
  router: DataRouter;
};

export function App({ router }: AppProps) {
  return (
    <StrictMode>
      <RouterProvider router={router} />
    </StrictMode>
  );
}
