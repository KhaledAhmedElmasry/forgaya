import { useRef, useState } from 'react';
import { useLibrary } from '@/shared/library/LibraryContext';
import { useProblemWords } from '@/shared/library/useProblemWords';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Notice } from '@/shared/ui/Notice';
import { TextButton } from '@/shared/ui/TextButton';
import { KeyForm } from './KeyForm';
import { Part, Row } from './Part';

/** The viewer's own key for TMDB, and how far the names and posters are. */
export function TmdbKey() {
  const { t } = useText();
  const { hasKey, matching, matchAgain } = useLibrary();
  const words = useProblemWords();
  const card = useRef<HTMLDivElement>(null);
  /** Each step takes away what was pressed, so the keyboard goes on from the card. */
  const goOn = () => card.current?.focus();

  return (
    <Part ref={card} tabIndex={-1} title={t('tmdb.title')}>
      {matching.state === 'failed' && (
        <Row
          action={hasKey && <Button onClick={matchAgain}>{t('tmdb.tryAgain')}</Button>}
        >
          <Notice kind="problem">{words(matching.problem)}</Notice>
        </Row>
      )}
      {hasKey === false && (
        <>
          <p className="max-w-2xl text-quiet">{t('tmdb.why')}</p>
          <KeyForm onSaved={goOn} />
        </>
      )}
      {hasKey && <SavedKey onStep={goOn} />}
    </Part>
  );
}

type SavedKeyProps = {
  onStep: () => void;
};

function SavedKey({ onStep }: SavedKeyProps) {
  const { t } = useText();
  const { matching, forgetKey } = useLibrary();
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
    <Row
      name={t('tmdb.label')}
      action={
        <>
          <TextButton onClick={() => show('remove')}>{t('tmdb.remove')}</TextButton>
          <Button look="second" onClick={() => show('change')}>
            {t('tmdb.change')}
          </Button>
        </>
      }
    >
      <p className="text-quiet text-sm">{t('tmdb.saved')}</p>
      {matching.state === 'running' && matching.progress.total > 0 && (
        <p role="status" className="text-quiet text-sm">
          {t('home.matching', matching.progress)}
        </p>
      )}
    </Row>
  );
}
