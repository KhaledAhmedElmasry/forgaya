import { useState } from 'react';
import { Outlet, useLocation, useNavigationType } from 'react-router';
import type { LinkState } from '@/shared/visits/visit';
import { CloseQuestion } from './CloseQuestion';
import { NextEpisode } from './NextEpisode';
import { PageFrame, type Visits } from './PageFrame';
import { PlayingBar } from './PlayingBar';
import { ProblemNotice } from './ProblemNotice';
import { SearchBar } from './SearchBar';
import { Sidebar } from './Sidebar';
import { UpdateQuestion } from './UpdateQuestion';
import { useSearch } from './useSearch';

/** The floating sidebar, beside it the page that is open, and under that what plays. */
export function AppShell() {
  const location = useLocation();
  const { pathname, search, state } = location;
  const isStepBack = useNavigationType() === 'POP';
  const [visits] = useState<Visits>(() => ({ pages: new Map(), hadFocus: false }));
  const { found, typed, type } = useSearch(location);
  const address = `${pathname}${search}`;

  return (
    <div className="flex h-full gap-8 pl-4">
      <div className="flex py-[30px]">
        <Sidebar />
      </div>
      <div className="flex min-w-0 flex-1 flex-col">
        <SearchBar text={typed} onType={type} />
        {/* A new one for each page, so none opens where the last was scrolled to. */}
        <PageFrame
          key={address}
          address={address}
          isBack={isStepBack || (state as LinkState | null)?.isBack === true}
          visits={visits}
        >
          <ProblemNotice />
          <Outlet context={found} />
        </PageFrame>
        <PlayingBar />
      </div>
      <NextEpisode />
      <UpdateQuestion />
      <CloseQuestion />
    </div>
  );
}
