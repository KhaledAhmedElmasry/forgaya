import { Outlet } from 'react-router';
import { Sidebar } from './Sidebar';

/** The floating sidebar, and beside it the page that is open. */
export function AppShell() {
  return (
    <div className="flex h-full gap-8 pl-4">
      <div className="flex py-[30px]">
        <Sidebar />
      </div>
      <main className="min-w-0 flex-1 overflow-y-auto py-[30px] pr-10">
        <Outlet />
      </main>
    </div>
  );
}
