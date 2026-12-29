import type { ReactNode } from 'react';
import { HelpLink } from '@/shared/library/HelpLink';
import { useLibrary } from '@/shared/library/LibraryContext';
import { useProblemWords } from '@/shared/library/useProblemWords';
import { useText } from '@/shared/text';
import { ButtonLink } from '@/shared/ui/Button';
import { Notice } from '@/shared/ui/Notice';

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
        <Row text={<Notice kind="problem">{words(matching.problem)}</Notice>}>
          <ButtonLink look="second" to="/settings">
            {t('home.openSettings')}
          </ButtonLink>
        </Row>
      )}
      {hasKey === false && matching.state !== 'failed' && (
        <Row text={<p>{t('home.keyText')}</p>}>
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
  text: ReactNode;
  children: ReactNode;
};

function Row({ text, children }: RowProps) {
  return (
    <div className="flex items-center justify-between gap-6 rounded-item bg-surface px-6 py-4">
      {text}
      <div className="shrink-0">{children}</div>
    </div>
  );
}
