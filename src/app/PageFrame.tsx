import { type ReactNode, useLayoutEffect, useRef, useState } from 'react';
import {
  newVisit,
  type PressedLink,
  type Visit,
  VisitContext,
} from '@/shared/visits/visit';
import type { Slide } from './slide';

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
  slide: Slide;
  children: ReactNode;
};

/**
 * The part of the window that scrolls. The router can only bring back how far the
 * whole window was scrolled, so this remembers it for the page.
 */
export function PageFrame({ address, isBack, visits, slide, children }: PageFrameProps) {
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
      visit.link = visits.hadFocus ? pressedIn(page) : null;
    };
  }, [address, visit, visits]);

  return (
    // The room on the left is for the shadow of the cards, which would be cut. On the right
    // it is 20 with the bar that scrolls, which keeps its place when there is nothing to scroll.
    <main
      ref={main}
      data-slide={slide}
      className="-ml-6 flex min-h-0 flex-1 flex-col overflow-y-scroll pt-1 pr-2 pb-5 pl-6"
    >
      <VisitContext value={visit}>{children}</VisitContext>
    </main>
  );
}

const linksTo = (page: HTMLElement, address: string) =>
  [...page.querySelectorAll('a')].filter((link) => link.getAttribute('href') === address);

function pressedIn(page: HTMLElement): PressedLink | null {
  const pressed = [...page.querySelectorAll('a')].find((link) => link.matches(':focus'));
  const address = pressed?.getAttribute('href');
  return pressed && address
    ? { address, index: linksTo(page, address).indexOf(pressed) }
    : null;
}

/**
 * What was pressed left with its page. The keyboard goes on from the same link when
 * the viewer comes back, and else from the title, which a screen reader then says.
 */
function focusOn(page: HTMLElement, link: PressedLink | null) {
  const links = link ? linksTo(page, link.address) : [];
  const pressed = links[link?.index ?? 0] ?? links[0];
  const title = page.querySelector('h1');
  if (pressed) {
    pressed.focus({ preventScroll: true });
  } else if (title) {
    title.tabIndex = -1;
    title.focus({ preventScroll: true });
  }
}
