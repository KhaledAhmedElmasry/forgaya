import { type RefObject, useLayoutEffect, useRef } from 'react';
import { NavLink } from 'react-router';
import { useText } from '@/shared/text';
import { Icon, type IconName } from '@/shared/ui/Icon';
import { Logo } from '@/shared/ui/Logo';

export function Sidebar() {
  const { t } = useText();
  const place = useRef<number | null>(null);

  return (
    <nav
      aria-label={t('sidebar.label')}
      className="flex w-[202px] shrink-0 flex-col gap-2 rounded-panel border border-line bg-deep px-[11px] pt-[23px] pb-[15px]"
    >
      <div className="mb-[28px] pl-[14px]">
        <Logo />
      </div>
      <SidebarLink to="/" icon="home" label={t('sidebar.home')} place={place} />
      <SidebarLink to="/movies" icon="movies" label={t('sidebar.movies')} place={place} />
      <SidebarLink to="/series" icon="series" label={t('sidebar.series')} place={place} />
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
  place: Place;
};

/** How far down the page that is open stands in the sidebar. */
type Place = RefObject<number | null>;

function SidebarLink({ to, icon, label, place }: SidebarLinkProps) {
  return (
    <NavLink
      to={to}
      draggable={false}
      className="presses group relative isolate flex h-[42px] items-center gap-[11px] rounded-item pl-[14px] hover:bg-raised aria-[current=page]:font-bold aria-[current=page]:text-main"
    >
      {({ isActive }) => (
        <>
          {isActive && <Marker place={place} />}
          <span className="opacity-75 group-aria-[current=page]:opacity-100">
            <Icon name={icon} />
          </span>
          {label}
        </>
      )}
    </NavLink>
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
      className="absolute inset-0 -z-10 flex animate-glide items-center rounded-item bg-main/14"
    >
      <span className="h-6 w-1 rounded-full bg-main" />
    </span>
  );
}
