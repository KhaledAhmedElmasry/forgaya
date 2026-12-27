import { useText } from '@/shared/text';
import { ButtonLink } from '@/shared/ui/Button';
import { EmptyState } from '@/shared/ui/EmptyState';
import type { IconName } from '@/shared/ui/Icon';
import { useLibrary } from './LibraryContext';

type EmptyShelfProps = {
  icon: IconName;
  title: string;
  text: string;
};

/** An empty page of the library. It leads to the folders until they are chosen. */
export function EmptyShelf(props: EmptyShelfProps) {
  const { t } = useText();
  const { library } = useLibrary();

  return (
    <EmptyState {...props}>
      {library === null && <ButtonLink to="/folders">{t('folders.choose')}</ButtonLink>}
    </EmptyState>
  );
}
