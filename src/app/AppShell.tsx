import { useState } from 'react';
import { Outlet, useLocation, useNavigationType } from 'react-router';
import { BehindContext } from '@/shared/ui/BigPicture';
import { TitleBar } from '@/shared/ui/TitleBar';
import type { LinkState } from '@/shared/visits/visit';
import { CloseQuestion } from './CloseQuestion';
import { NextEpisode } from './NextEpisode';
import { OpenedFromDesktop } from './OpenedFromDesktop';
import { PageFrame, type Visits } from './PageFrame';
import { PlayingBar } from './PlayingBar';
import { ProblemNotice } from './ProblemNotice';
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
      <div className="ground relative flex h-full flex-col overflow-hidden">
        <div ref={setBehind} className="absolute inset-0" />
        <div className="relative">
          <TitleBar />
        </div>
        <div className="relative flex min-h-0 flex-1 gap-6 pl-5">
          <div className="flex pt-1 pb-5">
            <Sidebar
              search={
                WITH_SEARCH.includes(pathname) ? { text: typed, onType: type } : undefined
              }
            />
          </div>
          <div className="relative flex min-w-0 flex-1 flex-col">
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
        </div>
        <NextEpisode />
        <UpdateQuestion />
        <CloseQuestion />
        <OpenedFromDesktop />
      </div>
    </BehindContext>
  );
}
