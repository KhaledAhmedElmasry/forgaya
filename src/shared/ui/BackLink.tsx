import { Link } from 'react-router';
import type { LinkState } from '@/shared/visits/visit';
import { Icon } from './Icon';

type BackLinkProps = {
  to: string;
  children: string;
};

const BACK: LinkState = { isBack: true };

/** Leads to the page above, as the viewer left it. */
export function BackLink({ to, children }: BackLinkProps) {
  return (
    <Link
      to={to}
      state={BACK}
      draggable={false}
      className="presses inline-flex items-center gap-1.5 font-bold hover:underline hover:underline-offset-4"
    >
      <Icon name="back" size={16} />
      <span dir="auto">{children}</span>
    </Link>
  );
}
