import { type ReactNode, useLayoutEffect, useRef, useState } from 'react';
import { newVisit, type Visit, VisitContext } from '@/shared/visits/visit';

/** The pages that were open before, by their address. */
export type Visits = {
  pages: Map<string, Visit>;
  /** Whether the keyboard was in the page that was just left, and not in the sidebar. */
  hadFocus: boolean;
};

type PageFrameProps = {
  address: string;
  isBack: boolean;
  visits: Visits;
  children: ReactNode;
};

/**
 * The part of the window that scrolls. The router can only bring back how far the
 * whole window was scrolled, so this remembers it for the page.
 */
export function PageFrame({ address, isBack, visits, children }: PageFrameProps) {
  const main = useRef<HTMLElement>(null);
  const [visit] = useState(() => (isBack && visits.pages.get(address)) || newVisit());

  useLayoutEffect(() => {
    const page = main.current;
    if (page === null) {
      return;
    }
    visits.pages.set(address, visit);
    page.scrollTop = visit.scrollTop;
    if (visits.hadFocus && document.activeElement === document.body) {
      focusOn(page, visit.link);
    }
    return () => {
      visit.scrollTop = page.scrollTop;
      visits.hadFocus = page.contains(document.activeElement);
      visit.link = visits.hadFocus ? addressOf(document.activeElement) : null;
    };
  }, [address, visit, visits]);

  return (
    // The room on the left is for the line around what has the focus, which would be cut.
    <main
      ref={main}
      className="-ml-2 flex min-h-0 flex-1 flex-col overflow-y-auto py-[30px] pr-10 pl-2"
    >
      <VisitContext value={visit}>{children}</VisitContext>
    </main>
  );
}

const addressOf = (element: Element | null) => element?.getAttribute('href') ?? null;

/**
 * What was pressed left with its page. The keyboard goes on from the same link when
 * the viewer comes back, and else from the title, which a screen reader then says.
 */
function focusOn(page: HTMLElement, link: string | null) {
  const pressed =
    link && [...page.querySelectorAll('a')].find((other) => addressOf(other) === link);
  const title = page.querySelector('h1');
  if (pressed) {
    pressed.focus({ preventScroll: true });
  } else if (title) {
    title.tabIndex = -1;
    title.focus({ preventScroll: true });
  }
}
