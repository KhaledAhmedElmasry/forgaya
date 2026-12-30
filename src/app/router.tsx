import { createHashRouter, Navigate, type RouteObject } from 'react-router';
import { FoldersPage } from '@/pages/folders/FoldersPage';
import { HelpPage } from '@/pages/help/HelpPage';
import { HomePage } from '@/pages/home/HomePage';
import { MovieSetPage } from '@/pages/movies/MovieSetPage';
import { MoviesPage } from '@/pages/movies/MoviesPage';
import { MovieTitlePage } from '@/pages/movies/MovieTitlePage';
import { NotificationsPage } from '@/pages/notifications/NotificationsPage';
import { SearchPage } from '@/pages/search/SearchPage';
import { SeriesPage } from '@/pages/series/SeriesPage';
import { SeriesTitlePage } from '@/pages/series/SeriesTitlePage';
import { LicensesPage } from '@/pages/settings/LicensesPage';
import { SettingsPage } from '@/pages/settings/SettingsPage';
import { TitlePage } from '@/pages/title/TitlePage';
import { AppShell } from './AppShell';

const routes: RouteObject[] = [
  {
    element: <AppShell />,
    children: [
      { index: true, element: <HomePage /> },
      { path: 'folders', element: <FoldersPage /> },
      { path: 'movies', element: <MoviesPage /> },
      { path: 'movies/sets/:id', element: <MovieSetPage /> },
      { path: 'movies/title/:name?', element: <MovieTitlePage /> },
      { path: 'movies/match/:name?', element: <TitlePage kind="movie" /> },
      { path: 'series', element: <SeriesPage /> },
      { path: 'series/title/:name?', element: <SeriesTitlePage /> },
      { path: 'series/match/:name?', element: <TitlePage kind="series" /> },
      { path: 'notifications', element: <NotificationsPage /> },
      { path: 'search', element: <SearchPage /> },
      { path: 'settings', element: <SettingsPage /> },
      { path: 'settings/help', element: <HelpPage /> },
      { path: 'settings/licenses', element: <LicensesPage /> },
      { path: '*', element: <Navigate to="/" replace /> },
    ],
  },
];

/** The page is kept after the `#`, because an installed app has no web server. */
export function createAppRouter() {
  return createHashRouter(routes);
}
