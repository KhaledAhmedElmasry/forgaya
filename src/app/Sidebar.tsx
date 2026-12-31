import { type RefObject, useLayoutEffect, useRef } from 'react';
import { NavLink } from 'react-router';
import { useNews } from '@/shared/news/NewsContext';
import { useText } from '@/shared/text';
import { Icon, type IconName } from '@/shared/ui/Icon';
import { Logo } from '@/shared/ui/Logo';
import { SearchBar, type SearchBarProps } from './SearchBar';

type SidebarProps = {
  /** Where the viewer looks through their titles. Other pages have no search. */
  search?: SearchBarProps | undefined;
};

/** The floating menu. */
export function Sidebar({ search }: SidebarProps) {
  const { t } = useText();
  const { news } = useNews();
  const place = useRef<number | null>(null);

  return (
    <div className="flex w-[226px] shrink-0 flex-col glass rounded-panel px-3 pt-6 pb-3">
      <div className="mb-[22px] pl-3">
        <Logo />
      </div>
      {/* Without the search its room closes, and the links under it move up. */}
      <div className="h-0 transition-[height,margin] duration-[240ms] ease-(--ease-arrive) has-[search]:mb-3 has-[search]:h-11">
        {search && <SearchBar {...search} />}
      </div>
      <nav
        aria-label={t('sidebar.label')}
        className="relative flex flex-1 flex-col gap-1"
      >
        <SidebarLink to="/" icon="home" label={t('sidebar.home')} place={place} />
        <SidebarLink
          to="/movies"
          icon="movies"
          label={t('sidebar.movies')}
          place={place}
        />
        <SidebarLink
          to="/series"
          icon="series"
          label={t('sidebar.series')}
          place={place}
        />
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
    </div>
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
      className="presses group relative isolate flex h-[46px] shrink-0 items-center gap-3 rounded-control pl-3.5 font-[550] [transition-property:background-color,scale] not-aria-[current=page]:hover:bg-text/10 aria-[current=page]:font-bold aria-[current=page]:text-deep"
    >
      {({ isActive }) => (
        <>
          {isActive && <Marker place={place} />}
          <Icon name={icon} size={20} />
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
    <span className="mr-3.5 ml-auto shrink-0 animate-pop font-bold tabular-nums">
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
      className="absolute inset-0 -z-10 chosen animate-glide rounded-control"
    />
  );
}
