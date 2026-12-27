import { Outlet, useLocation } from 'react-router';
import { ProblemNotice } from './ProblemNotice';
import { Sidebar } from './Sidebar';

/** The floating sidebar, and beside it the page that is open. */
export function AppShell() {
  const { pathname } = useLocation();

  return (
    <div className="flex h-full gap-8 pl-4">
      <div className="flex py-[30px]">
        <Sidebar />
      </div>
      {/* A new one for each page, so none opens where the last was scrolled to. */}
      <main
        key={pathname}
        className="flex min-w-0 flex-1 flex-col overflow-y-auto py-[30px] pr-10"
      >
        <ProblemNotice />
        <Outlet />
      </main>
    </div>
  );
}
