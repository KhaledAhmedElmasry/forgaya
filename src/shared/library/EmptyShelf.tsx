import { useText } from '@/shared/text';
import { ButtonLink } from '@/shared/ui/Button';
import { EmptyState } from '@/shared/ui/EmptyState';
import { useLibrary } from './LibraryContext';

type EmptyShelfProps = {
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
