import { useState } from 'react';
import { useNavigate } from 'react-router';
import { type PickedFolder, pickMainFolder } from '@/shared/bridge/library';
import { useLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Page } from '@/shared/ui/Page';
import { Section } from '@/shared/ui/Section';
import { SubfolderChoice } from './SubfolderChoice';

/** The viewer picks a main folder, then says which folder in it holds what. */
export function FoldersPage() {
  const { t } = useText();
  const [main, setMain] = useState<PickedFolder | null>(null);
  const [isPicking, setPicking] = useState(false);

  const pick = async () => {
    setPicking(true);
    try {
      const picked = await pickMainFolder(t('folders.chooseMain'));
      // The window was closed without a choice, so the last one stays.
      if (picked !== null) {
        setMain(picked);
      }
    } finally {
      setPicking(false);
    }
  };

  return (
    <Page title={t('folders.title')}>
      <Section title={t('folders.mainTitle')}>
        <div className="flex flex-col items-start gap-5 rounded-card bg-surface px-6 py-5">
          <p className="max-w-2xl text-info">{t('folders.mainText')}</p>
          {main !== null && <p className="font-bold wrap-anywhere">{main.path}</p>}
          <Button
            look={main === null ? 'main' : 'second'}
            disabled={isPicking}
            onClick={pick}
          >
            {main === null ? t('folders.chooseMain') : t('folders.chooseAnother')}
          </Button>
        </div>
      </Section>
      {main !== null &&
        (main.subfolders.length < 2 ? (
          <p role="status">{t('folders.needsTwo')}</p>
        ) : (
          <WhichFolders key={main.path} main={main} />
        ))}
    </Page>
  );
}

type WhichFoldersProps = {
  main: PickedFolder;
};

function WhichFolders({ main }: WhichFoldersProps) {
  const { t } = useText();
  const { scan, chooseFolders } = useLibrary();
  const goTo = useNavigate();
  const [movies, setMovies] = useState<string | null>(null);
  const [series, setSeries] = useState<string | null>(null);

  const isScanning = scan.state === 'running';

  const start = async () => {
    if (movies !== null && series !== null) {
      const isSaved = await chooseFolders({ main: main.path, movies, series });
      if (isSaved) {
        goTo('/');
      }
    }
  };

  return (
    <>
      <SubfolderChoice
        question={t('folders.moviesQuestion')}
        subfolders={main.subfolders}
        chosen={movies}
        taken={series}
        onChoose={setMovies}
      />
      <SubfolderChoice
        question={t('folders.seriesQuestion')}
        subfolders={main.subfolders}
        chosen={series}
        taken={movies}
        onChoose={setSeries}
      />
      <div>
        <Button
          disabled={movies === null || series === null || isScanning}
          onClick={start}
        >
          {isScanning ? t('settings.scanning') : t('folders.scan')}
        </Button>
      </div>
    </>
  );
}
