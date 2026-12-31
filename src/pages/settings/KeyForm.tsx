import { type SubmitEvent, useId, useState } from 'react';
import { type Problem, problemFrom } from '@/shared/bridge/library';
import { openTmdbKeyPage } from '@/shared/bridge/titles';
import { useLibrary } from '@/shared/library/LibraryContext';
import { useProblemWords } from '@/shared/library/useProblemWords';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Notice } from '@/shared/ui/Notice';
import { TextBox } from '@/shared/ui/TextBox';

type KeyFormProps = {
  onSaved: () => void;
  /** Given when there is a key already, so the viewer can change their mind. */
  onCancel?: () => void;
};

/** Says where to get a key, and takes it. */
export function KeyForm({ onSaved, onCancel }: KeyFormProps) {
  const { t } = useText();
  const { saveKey } = useLibrary();
  const words = useProblemWords();
  const id = useId();
  const [isChecking, setChecking] = useState(false);
  const [problem, setProblem] = useState<Problem | null>(null);
  const [hasNoBrowser, setNoBrowser] = useState(false);

  // The key stays in the box alone, and is never in the state of the screens.
  const submit = async (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault();
    const key = String(new FormData(event.currentTarget).get('key'));
    setChecking(true);
    setProblem(null);
    try {
      await saveKey(key);
      onSaved();
    } catch (thrown) {
      setProblem(problemFrom(thrown));
      setChecking(false);
    }
  };

  const openPage = async () => {
    setNoBrowser(!(await openTmdbKeyPage().catch(() => false)));
  };

  return (
    <form onSubmit={submit} className="flex w-full max-w-2xl flex-col items-start gap-4">
      <ol className="flex list-decimal flex-col gap-2 pl-5 marker:text-quiet">
        <li>{t('tmdb.step1')}</li>
        <li>{t('tmdb.step2')}</li>
        <li>{t('tmdb.step3')}</li>
      </ol>
      <Button look="second" onClick={openPage}>
        {t('tmdb.openPage')}
      </Button>
      {hasNoBrowser && <p className="select-text">{t('tmdb.pageFailed')}</p>}
      <div className="w-full">
        <label htmlFor={id} className="mb-2 block font-bold">
          {t('tmdb.label')}
        </label>
        <div className="flex gap-3">
          <TextBox id={id} name="key" type="password" required />
          <Button type="submit" disabled={isChecking}>
            {isChecking ? t('tmdb.checking') : t('tmdb.save')}
          </Button>
          {onCancel && (
            <Button look="second" disabled={isChecking} onClick={onCancel}>
              {t('tmdb.cancel')}
            </Button>
          )}
        </div>
        <p className="mt-2 text-quiet text-sm">{t('tmdb.where')}</p>
      </div>
      {problem && (
        <Notice kind="problem" role="alert">
          {words(problem)}
        </Notice>
      )}
    </form>
  );
}
