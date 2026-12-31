import { useRef, useState } from 'react';
import { useLibrary } from '@/shared/library/LibraryContext';
import { useProblemWords } from '@/shared/library/useProblemWords';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Notice } from '@/shared/ui/Notice';
import { Section } from '@/shared/ui/Section';
import { KeyForm } from './KeyForm';

/** The viewer's own key for TMDB, and how far the names and posters are. */
export function TmdbKey() {
  const { t } = useText();
  const { hasKey, matching } = useLibrary();
  const words = useProblemWords();
  const card = useRef<HTMLDivElement>(null);
  /** Each step takes away what was pressed, so the keyboard goes on from the card. */
  const goOn = () => card.current?.focus();

  return (
    <Section isBeside title={t('tmdb.title')}>
      <div
        ref={card}
        tabIndex={-1}
        className="flex flex-col items-start gap-5 raised rounded-card p-6"
      >
        {matching.state === 'failed' && (
          <Notice kind="problem">{words(matching.problem)}</Notice>
        )}
        {hasKey === false && (
          <>
            <p className="max-w-2xl text-quiet">{t('tmdb.why')}</p>
            <KeyForm onSaved={goOn} />
          </>
        )}
        {hasKey && <SavedKey onStep={goOn} />}
      </div>
    </Section>
  );
}

type SavedKeyProps = {
  onStep: () => void;
};

function SavedKey({ onStep }: SavedKeyProps) {
  const { t } = useText();
  const { matching, matchAgain, forgetKey } = useLibrary();
  const [open, setOpen] = useState<'change' | 'remove' | null>(null);
  const show = (next: typeof open) => {
    setOpen(next);
    onStep();
  };
  const close = () => show(null);

  if (open === 'change') {
    return <KeyForm onSaved={close} onCancel={close} />;
  }
  if (open === 'remove') {
    return (
      <>
        <p className="max-w-2xl">{t('tmdb.removeText')}</p>
        <div className="flex gap-3">
          <Button onClick={close}>{t('tmdb.removeNo')}</Button>
          <Button look="danger" onClick={() => forgetKey().then(onStep)}>
            {t('tmdb.removeYes')}
          </Button>
        </div>
      </>
    );
  }
  return (
    <>
      <p className="text-quiet">{t('tmdb.saved')}</p>
      {matching.state === 'running' && matching.progress.total > 0 && (
        <p role="status">{t('home.matching', matching.progress)}</p>
      )}
      <div className="flex flex-wrap gap-3">
        {matching.state === 'failed' && (
          <Button onClick={matchAgain}>{t('tmdb.tryAgain')}</Button>
        )}
        <Button look="second" onClick={() => show('change')}>
          {t('tmdb.change')}
        </Button>
        <Button look="second" onClick={() => show('remove')}>
          {t('tmdb.remove')}
        </Button>
      </div>
    </>
  );
}
