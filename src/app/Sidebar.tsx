import { type RefObject, useLayoutEffect, useRef } from 'react';
import { NavLink } from 'react-router';
import { useNews } from '@/shared/news/NewsContext';
import { useText } from '@/shared/text';
import { Icon, type IconName } from '@/shared/ui/Icon';
import { Logo } from '@/shared/ui/Logo';

export function Sidebar() {
  const { t } = useText();
  const { news } = useNews();
  const place = useRef<number | null>(null);

  return (
    <nav
      aria-label={t('sidebar.label')}
      className="flex w-[216px] shrink-0 flex-col gap-2 glass relative rounded-panel px-[11px] pt-[23px] pb-[15px]"
    >
      <div className="mb-[26px] pl-[14px]">
        <Logo />
      </div>
      <SidebarLink to="/" icon="home" label={t('sidebar.home')} place={place} />
      <SidebarLink to="/movies" icon="movies" label={t('sidebar.movies')} place={place} />
      <SidebarLink to="/series" icon="series" label={t('sidebar.series')} place={place} />
      <SidebarLink
        to="/notifications"
        icon="bell"
        label={t('sidebar.notifications')}
        count={news?.unread}
        place={place}
      />
      <div className="flex-1" />
      <SidebarLink
        to="/settings"
        icon="settings"
        label={t('sidebar.settings')}
        place={place}
      />
    </nav>
  );
}

type SidebarLinkProps = {
  to: string;
  icon: IconName;
  label: string;
  /** How many new things are there. */
  count?: number | undefined;
  place: Place;
};

/** How far down the page that is open stands in the sidebar. */
type Place = RefObject<number | null>;

function SidebarLink({ to, icon, label, count = 0, place }: SidebarLinkProps) {
  return (
    <NavLink
      to={to}
      draggable={false}
      className="presses group relative isolate flex h-11 items-center gap-[11px] rounded-[13px] pl-[14px] font-medium hover:bg-text/10 aria-[current=page]:font-bold aria-[current=page]:text-main"
    >
      {({ isActive }) => (
        <>
          {isActive && <Marker place={place} />}
          <span className="opacity-75 group-aria-[current=page]:opacity-100">
            <Icon name={icon} />
          </span>
          {label}
          {count > 0 && <Count>{count}</Count>}
        </>
      )}
    </NavLink>
  );
}

/** The number shows at most two signs, and a screen reader says all of it. */
function Count({ children: count }: { children: number }) {
  const { t } = useText();

  return (
    <span className="mr-2 ml-auto flex h-[21px] shrink-0 min-w-[21px] animate-pop items-center justify-center rounded-full bg-main px-1.5 font-bold text-[13px] text-deep">
      <span aria-hidden="true">{count > 99 ? '99+' : count}</span>
      <span className="sr-only">{t('sidebar.unread', { count })}</span>
    </span>
  );
}

/** Lies behind the page that is open, and glides there from the one before. */
function Marker({ place }: { place: Place }) {
  const marker = useRef<HTMLSpanElement>(null);

  useLayoutEffect(() => {
    const top = marker.current?.parentElement?.offsetTop ?? 0;
    const from = place.current ?? top;
    marker.current?.style.setProperty('--glide-from', `${from - top}px`);
    place.current = top;
  }, [place]);

  return (
    <span
      ref={marker}
      className="absolute inset-0 -z-10 sunk flex animate-glide items-center rounded-[13px]"
    >
      <span className="h-6 w-1 rounded-full bg-main" />
    </span>
  );
}
