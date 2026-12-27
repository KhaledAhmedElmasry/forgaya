import { Outlet } from 'react-router';
import { ProblemNotice } from './ProblemNotice';
import { Sidebar } from './Sidebar';

/** The floating sidebar, and beside it the page that is open. */
export function AppShell() {
  return (
    <div className="flex h-full gap-8 pl-4">
      <div className="flex py-[30px]">
        <Sidebar />
      </div>
      <main className="flex min-w-0 flex-1 flex-col overflow-y-auto py-[30px] pr-10">
        <ProblemNotice />
        <Outlet />
      </main>
    </div>
  );
}
