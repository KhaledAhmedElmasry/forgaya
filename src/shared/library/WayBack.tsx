import { useLocation } from 'react-router';
import { useText } from '@/shared/text';
import { BackLink } from '@/shared/ui/BackLink';
import { type LinkState, useKept } from '@/shared/visits/visit';

type WayBackProps = {
  /** The page above, for who did not come from the search. */
  to: string;
  children: string;
};

/** Leads from a title or a set to where the viewer found it. */
export function WayBack({ to, children }: WayBackProps) {
  const { t } = useText();
  const state = useLocation().state as LinkState | null;
  const [isFromSearch] = useKept('isFromSearch', state?.isFromSearch === true);

  return isFromSearch ? (
    <BackLink to="/search">{t('search.back')}</BackLink>
  ) : (
    <BackLink to={to}>{children}</BackLink>
  );
}
