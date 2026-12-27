import type { ReactNode } from 'react';
import { HelpLink } from '@/shared/library/HelpLink';
import { useLibrary } from '@/shared/library/LibraryContext';
import { useProblemWords } from '@/shared/library/useProblemWords';
import { useText } from '@/shared/text';
import { ButtonLink } from '@/shared/ui/Button';

/** Says how far the names and posters are, and what the viewer can do for them. */
export function TitlesNotice() {
  const { t } = useText();
  const { library, hasKey, matching } = useLibrary();
  const words = useProblemWords();

  if (!library) {
    return null;
  }
  return (
    <div className="flex flex-col gap-3 empty:hidden">
      {matching.state === 'failed' && (
        <Row text={words(matching.problem)}>
          <ButtonLink look="second" to="/settings">
            {t('home.openSettings')}
          </ButtonLink>
        </Row>
      )}
      {hasKey === false && matching.state !== 'failed' && (
        <Row text={t('home.keyText')}>
          <ButtonLink to="/settings">{t('tmdb.add')}</ButtonLink>
        </Row>
      )}
      {matching.state === 'running' && matching.progress.total > 0 && (
        <p role="status" className="rounded-item bg-surface px-6 py-4 text-info">
          {t('home.matching', matching.progress)}
        </p>
      )}
      <HelpLink />
    </div>
  );
}

type RowProps = {
  text: string;
  children: ReactNode;
};

function Row({ text, children }: RowProps) {
  return (
    <div className="flex items-center justify-between gap-6 rounded-item bg-surface px-6 py-4">
      <p className="wrap-anywhere">{text}</p>
      <div className="shrink-0">{children}</div>
    </div>
  );
}
