import { Link } from 'react-router';
import { useText } from '@/shared/text';
import { Icon } from '@/shared/ui/Icon';
import { useLibrary } from './LibraryContext';
import { titlesToFix } from './titles';

type HelpLinkProps = {
  /** The viewer just helped with one, so it speaks of the others. */
  isAfterOne?: boolean;
};

/** Leads to the titles and files that no rule could place, if there are any. */
export function HelpLink({ isAfterOne = false }: HelpLinkProps) {
  const { t } = useText();
  const { library, scan } = useLibrary();

  const unreadable = scan.state === 'done' ? scan.check.unreadable.length : 0;
  const count = library
    ? titlesToFix(library).length + library.unclear.length + unreadable
    : 0;
  if (count === 0) {
    return null;
  }
  return (
    <Link
      to="/settings/help"
      draggable={false}
      className="presses-little flex items-center justify-between gap-6 rounded-item border border-line bg-surface px-6 py-4 font-bold hover:border-main"
    >
      {isAfterOne ? t('help.more', { count }) : t('help.link', { count })}
      <span className="text-main">
        <Icon name="next" size={18} />
      </span>
    </Link>
  );
}
