import { createHashRouter, Navigate, type RouteObject } from 'react-router';
import { HomePage } from '@/pages/home/HomePage';
import { MoviesPage } from '@/pages/movies/MoviesPage';
import { SearchPage } from '@/pages/search/SearchPage';
import { SeriesPage } from '@/pages/series/SeriesPage';
import { SettingsPage } from '@/pages/settings/SettingsPage';
import { AppShell } from './AppShell';

const routes: RouteObject[] = [
  {
    element: <AppShell />,
    children: [
      { index: true, element: <HomePage /> },
      { path: 'movies', element: <MoviesPage /> },
      { path: 'series', element: <SeriesPage /> },
      { path: 'search', element: <SearchPage /> },
      { path: 'settings', element: <SettingsPage /> },
      { path: '*', element: <Navigate to="/" replace /> },
    ],
  },
];

/** The page is kept after the `#`, because an installed app has no web server. */
export function createAppRouter() {
  return createHashRouter(routes);
}
