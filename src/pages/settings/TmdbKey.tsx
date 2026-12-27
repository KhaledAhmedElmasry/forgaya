import { useState } from 'react';
import { useLibrary } from '@/shared/library/LibraryContext';
import { useProblemWords } from '@/shared/library/useProblemWords';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Section } from '@/shared/ui/Section';
import { KeyForm } from './KeyForm';

/** The viewer's own key for TMDB, and how far the names and posters are. */
export function TmdbKey() {
  const { t } = useText();
  const { hasKey, matching } = useLibrary();
  const words = useProblemWords();

  return (
    <Section title={t('tmdb.title')}>
      <div className="flex flex-col items-start gap-5 rounded-card bg-surface px-6 py-5">
        {matching.state === 'failed' && (
          <p className="wrap-anywhere">{words(matching.problem)}</p>
        )}
        {hasKey === false && (
          <>
            <p className="max-w-2xl text-info">{t('tmdb.why')}</p>
            <KeyForm />
          </>
        )}
        {hasKey && <SavedKey />}
      </div>
    </Section>
  );
}

function SavedKey() {
  const { t } = useText();
  const { matching, matchAgain, forgetKey } = useLibrary();
  const [open, setOpen] = useState<'change' | 'remove' | null>(null);
  const close = () => setOpen(null);

  if (open === 'change') {
    return <KeyForm onClose={close} />;
  }
  if (open === 'remove') {
    return (
      <>
        <p className="max-w-2xl">{t('tmdb.removeText')}</p>
        <div className="flex gap-3">
          <Button onClick={close}>{t('tmdb.removeNo')}</Button>
          <Button look="second" onClick={forgetKey}>
            {t('tmdb.removeYes')}
          </Button>
        </div>
      </>
    );
  }
  return (
    <>
      <p className="text-info">{t('tmdb.saved')}</p>
      {matching.state === 'running' && matching.progress.total > 0 && (
        <p role="status">{t('home.matching', matching.progress)}</p>
      )}
      <div className="flex flex-wrap gap-3">
        {matching.state === 'failed' && (
          <Button onClick={matchAgain}>{t('tmdb.tryAgain')}</Button>
        )}
        <Button look="second" onClick={() => setOpen('change')}>
          {t('tmdb.change')}
        </Button>
        <Button look="second" onClick={() => setOpen('remove')}>
          {t('tmdb.remove')}
        </Button>
      </div>
    </>
  );
}
