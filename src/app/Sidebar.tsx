import { NavLink } from 'react-router';
import { useText } from '@/shared/text';
import { Icon, type IconName } from '@/shared/ui/Icon';
import { Logo } from '@/shared/ui/Logo';

export function Sidebar() {
  const { t } = useText();

  return (
    <nav
      aria-label={t('sidebar.label')}
      className="flex w-[202px] shrink-0 flex-col gap-2 rounded-panel border border-line bg-deep px-[11px] pt-[23px] pb-[15px]"
    >
      <div className="mb-[28px] pl-[14px]">
        <Logo />
      </div>
      <SidebarLink to="/" icon="home" label={t('sidebar.home')} />
      <SidebarLink to="/movies" icon="movies" label={t('sidebar.movies')} />
      <SidebarLink to="/series" icon="series" label={t('sidebar.series')} />
      <SidebarLink to="/search" icon="search" label={t('sidebar.search')} />
      <div className="flex-1" />
      <SidebarLink to="/settings" icon="settings" label={t('sidebar.settings')} />
    </nav>
  );
}

type SidebarLinkProps = {
  to: string;
  icon: IconName;
  label: string;
};

function SidebarLink({ to, icon, label }: SidebarLinkProps) {
  return (
    <NavLink
      to={to}
      draggable={false}
      className="group relative flex h-[42px] items-center gap-[11px] rounded-item pl-[14px] hover:bg-raised aria-[current=page]:bg-main/14 aria-[current=page]:font-bold aria-[current=page]:text-main"
    >
      <span className="absolute left-0 hidden h-6 w-1 rounded-full bg-main group-aria-[current=page]:block" />
      <span className="opacity-75 group-aria-[current=page]:opacity-100">
        <Icon name={icon} />
      </span>
      {label}
    </NavLink>
  );
}
