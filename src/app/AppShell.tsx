import { useState } from 'react';
import { Outlet, useLocation, useNavigationType } from 'react-router';
import type { LinkState } from '@/shared/visits/visit';
import { PageFrame, type Visits } from './PageFrame';
import { ProblemNotice } from './ProblemNotice';
import { Sidebar } from './Sidebar';

/** The floating sidebar, and beside it the page that is open. */
export function AppShell() {
  const { pathname, search, state } = useLocation();
  const isStepBack = useNavigationType() === 'POP';
  const [visits] = useState<Visits>(() => ({ pages: new Map(), hadFocus: false }));
  const address = `${pathname}${search}`;

  return (
    <div className="flex h-full gap-8 pl-4">
      <div className="flex py-[30px]">
        <Sidebar />
      </div>
      {/* A new one for each page, so none opens where the last was scrolled to. */}
      <PageFrame
        key={address}
        address={address}
        isBack={isStepBack || (state as LinkState | null)?.isBack === true}
        visits={visits}
      >
        <ProblemNotice />
        <Outlet />
      </PageFrame>
    </div>
  );
}
