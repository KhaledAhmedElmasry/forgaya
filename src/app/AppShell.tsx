import { useState } from 'react';
import { Outlet, useLocation, useNavigationType } from 'react-router';
import { BehindContext } from '@/shared/ui/BigPicture';
import type { LinkState } from '@/shared/visits/visit';
import { CloseQuestion } from './CloseQuestion';
import { NextEpisode } from './NextEpisode';
import { OpenedFromDesktop } from './OpenedFromDesktop';
import { PageFrame, type Visits } from './PageFrame';
import { PlayingBar } from './PlayingBar';
import { ProblemNotice } from './ProblemNotice';
import { SearchBar } from './SearchBar';
import { Sidebar } from './Sidebar';
import { type Slide, slideBetween } from './slide';
import { UpdateQuestion } from './UpdateQuestion';
import { useSearch } from './useSearch';

/** Where the viewer looks through their titles. Any other page has no search bar. */
const WITH_SEARCH = ['/', '/movies', '/series', '/search'];

/** The floating sidebar, beside it the page that is open, and under that what plays. */
export function AppShell() {
  const location = useLocation();
  const { pathname, search, state } = location;
  const isStepBack = useNavigationType() === 'POP';
  const [visits] = useState<Visits>(() => ({ pages: new Map(), hadFocus: false }));
  const { found, typed, type } = useSearch(location);
  const address = `${pathname}${search}`;
  /** Where a page puts its big picture. */
  const [behind, setBehind] = useState<HTMLElement | null>(null);
  const [shown, show] = useState<{ pathname: string; slide: Slide }>({
    pathname,
    slide: 'still',
  });

  if (shown.pathname !== pathname) {
    show({ pathname, slide: slideBetween(shown.pathname, pathname) });
  }

  return (
    <BehindContext value={behind}>
      <div className="relative flex h-full gap-8 overflow-hidden pl-4">
        <div aria-hidden="true" className="glows absolute inset-0" />
        <div
          ref={setBehind}
          className="absolute inset-x-0 top-0 h-[clamp(480px,74vh,1100px)]"
        />
        <div className="relative flex py-[30px]">
          <Sidebar />
        </div>
        <div className="relative flex min-w-0 flex-1 flex-col">
          {WITH_SEARCH.includes(pathname) && <SearchBar text={typed} onType={type} />}
          {/* A new one for each page, so none opens where the last was scrolled to. */}
          <PageFrame
            key={address}
            address={address}
            isBack={isStepBack || (state as LinkState | null)?.isBack === true}
            visits={visits}
            slide={shown.slide}
          >
            <ProblemNotice />
            <Outlet context={found} />
          </PageFrame>
          <PlayingBar />
        </div>
        <NextEpisode />
        <UpdateQuestion />
        <CloseQuestion />
        <OpenedFromDesktop />
      </div>
    </BehindContext>
  );
}
