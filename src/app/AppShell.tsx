import { Outlet, useLocation } from 'react-router';
import { NextEpisode } from './NextEpisode';
import { PlayingBar } from './PlayingBar';
import { ProblemNotice } from './ProblemNotice';
import { Sidebar } from './Sidebar';

/** The floating sidebar, beside it the page that is open, and under that what plays. */
export function AppShell() {
  const { pathname } = useLocation();

  return (
    <div className="flex h-full gap-8 pl-4">
      <div className="flex py-[30px]">
        <Sidebar />
      </div>
      <div className="flex min-w-0 flex-1 flex-col">
        {/* A new one for each page, so none opens where the last was scrolled to. The
            room at its left is for the ring around what the keyboard is on. */}
        <main
          key={pathname}
          className="-ml-1 flex min-h-0 flex-1 flex-col overflow-y-auto py-[30px] pr-10 pl-1"
        >
          <ProblemNotice />
          <Outlet />
        </main>
        <PlayingBar />
      </div>
      <NextEpisode />
    </div>
  );
}
