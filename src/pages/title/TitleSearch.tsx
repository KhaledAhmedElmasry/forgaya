import { type SubmitEvent, useEffect, useEffectEvent, useId, useState } from 'react';
import { type Problem, problemFrom, type Title } from '@/shared/bridge/library';
import { type FoundTitle, searchTitles } from '@/shared/bridge/titles';
import { useLibrary } from '@/shared/library/LibraryContext';
import { Poster } from '@/shared/library/Poster';
import { needsHelp } from '@/shared/library/titles';
import { useProblemWords } from '@/shared/library/useProblemWords';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Notice } from '@/shared/ui/Notice';
import { Section } from '@/shared/ui/Section';
import { TextBox } from '@/shared/ui/TextBox';

type TitleSearchProps = {
  title: Title;
  /** The answer of the viewer is saved. */
  onAnswer: () => void;
};

/** Finds titles on TMDB for the viewer to pick the right one. */
export function TitleSearch({ title, onAnswer }: TitleSearchProps) {
  const { t } = useText();
  const { pick, keepName } = useLibrary();
  const words = useProblemWords();
  const id = useId();
  const [text, setText] = useState(title.fileTitle);
  const [found, setFound] = useState<FoundTitle[] | null>(null);
  const [problem, setProblem] = useState<Problem | null>(null);
  const [work, setWork] = useState<'search' | 'answer' | null>(null);
  const isBusy = work !== null;
  const isAsked = needsHelp(title);

  /** One thing at a time, and what goes wrong is said here. */
  const run = async (kind: typeof work, step: () => Promise<void>) => {
    setWork(kind);
    setProblem(null);
    try {
      await step();
    } catch (thrown) {
      setProblem(problemFrom(thrown));
    } finally {
      setWork(null);
    }
  };

  const search = () =>
    run('search', async () => {
      // What was found for other words says nothing about these.
      setFound(null);
      setFound(await searchTitles(title.key.kind, text));
    });
  /** The answer is saved, so the list has done its work. */
  const answer = (step: Promise<void>) =>
    run('answer', async () => {
      await step;
      setFound(null);
      onAnswer();
    });

  // An open question comes with its answers. A match that is there does not.
  const searchAtOnce = useEffectEvent(() => {
    if (!isBusy && found === null) {
      search();
    }
  });
  useEffect(() => {
    if (isAsked) {
      searchAtOnce();
    }
  }, [isAsked]);

  const submit = (event: SubmitEvent) => {
    event.preventDefault();
    search();
  };

  return (
    <Section title={t('titlePage.searchTitle')}>
      <form onSubmit={submit} className="flex flex-wrap items-center gap-3">
        <div className="min-w-60 max-w-lg flex-1">
          <TextBox
            type="search"
            aria-label={t('titlePage.search')}
            aria-describedby={id}
            value={text}
            onChange={(event) => setText(event.target.value)}
          />
        </div>
        <Button type="submit" disabled={isBusy || text.trim() === ''}>
          {t('titlePage.searchButton')}
        </Button>
        {title.state !== 'kept' && (
          <Button
            look="second"
            disabled={isBusy}
            onClick={() => answer(keepName(title.key))}
          >
            {t('titlePage.keepName')}
          </Button>
        )}
      </form>
      <p id={id} className="-mt-1 text-info text-sm">
        {t('titlePage.searchHint')}
      </p>
      {problem && (
        <div className="rounded-item border border-line bg-surface px-6 py-4">
          <Notice kind="problem" role="alert">
            {words(problem)}
          </Notice>
        </div>
      )}
      {work === 'search' && <p className="text-info">{t('titlePage.searching')}</p>}
      {found?.length === 0 && <p>{t('titlePage.nothing')}</p>}
      {found !== null && found.length > 0 && (
        <ul
          aria-label={t('titlePage.results')}
          className="grid grid-cols-[repeat(auto-fill,minmax(130px,1fr))] gap-5"
        >
          {found.map((hit) => (
            <li key={hit.id}>
              <FoundCard
                found={hit}
                isMovie={title.key.kind === 'movie'}
                isDisabled={isBusy}
                onPick={() => answer(pick(title.key, hit.id))}
              />
            </li>
          ))}
        </ul>
      )}
    </Section>
  );
}

type FoundCardProps = {
  found: FoundTitle;
  isMovie: boolean;
  isDisabled: boolean;
  onPick: () => void;
};

function FoundCard({ found, isMovie, isDisabled, onPick }: FoundCardProps) {
  const { title, year, poster } = found;

  return (
    <button
      type="button"
      aria-label={year === null ? title : `${title} ${year}`}
      disabled={isDisabled}
      onClick={onPick}
      className="group block w-full text-left disabled:opacity-50"
    >
      <span className="lifts block aspect-2/3 overflow-hidden rounded-card border border-line bg-surface group-hover:border-main">
        <Poster file={poster} icon={isMovie ? 'movies' : 'series'} />
      </span>
      <span
        dir="auto"
        className="mt-2 line-clamp-2 text-left font-bold text-sm leading-snug wrap-anywhere"
      >
        {title}
      </span>
      {year !== null && <span className="block text-info text-sm">{year}</span>}
    </button>
  );
}
