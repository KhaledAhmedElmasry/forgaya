import { useEffect, useState } from 'react';
import { useText } from '@/shared/text';
import { BackLink } from '@/shared/ui/BackLink';
import { Page } from '@/shared/ui/Page';

/** What the makers of the libraries and the font want to be said. The build writes it. */
const FILE = '/licenses.txt';

export function LicensesPage() {
  const { t } = useText();
  const [words, setWords] = useState('');

  useEffect(() => {
    const leaving = new AbortController();
    readFile(leaving.signal).then(setWords, () => {
      if (!leaving.signal.aborted) {
        setWords(t('settings.licensesMissing'));
      }
    });
    return () => leaving.abort();
  }, [t]);

  return (
    <Page
      title={t('settings.licenses')}
      back={<BackLink to="/settings">{t('settings.title')}</BackLink>}
    >
      <p className="whitespace-pre-wrap text-quiet text-sm wrap-anywhere select-text">
        {words}
      </p>
    </Page>
  );
}

async function readFile(signal: AbortSignal) {
  const answer = await fetch(FILE, { signal });
  if (!answer.ok) {
    throw new Error(`${FILE} is not there`);
  }
  return answer.text();
}
