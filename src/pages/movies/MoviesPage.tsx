import { useMemo } from 'react';
import type { MovieCard as Card, Movie } from '@/shared/bridge/library';
import { MovieCard, SetCard } from '@/shared/library/cards/cards';
import { EmptyShelf } from '@/shared/library/EmptyShelf';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { OnTop } from '@/shared/library/shelf/OnTop';
import { moviesOnShelf } from '@/shared/library/shelf/shelfOrder';
import { TitleShelf } from '@/shared/library/shelf/TitleShelf';
import { moviesOf } from '@/shared/library/titles';
import { useTimeWords } from '@/shared/library/useTimeWords';
import { PlayButton } from '@/shared/playing/PlayButton';
import { useText } from '@/shared/text';
import { Page } from '@/shared/ui/Page';

export function MoviesPage() {
  const { t } = useText();
  const library = useSavedLibrary();

  if (library?.movies.length) {
    return <Movies cards={library.movies} />;
  }
  return (
    <Page title={t('movies.title')}>
      {library !== undefined && (
        <EmptyShelf title={t('movies.emptyTitle')} text={t('movies.emptyText')} />
      )}
    </Page>
  );
}

function Movies({ cards }: { cards: Card[] }) {
  const { t } = useText();
  const time = useTimeWords();
  const movies = useMemo(() => moviesOf(cards), [cards]);
  const shelf = useMemo(() => moviesOnShelf(cards), [cards]);

  return (
    <div className="flex min-h-full flex-col gap-[30px]">
      <OnTop
        titles={movies}
        factsOf={({ year, minutes }) =>
          [year, minutes && time.length(minutes)].filter(Boolean).join(', ')
        }
        playOf={(movie) => <PlayMovie movie={movie} />}
      />
      <TitleShelf title={t('movies.title')} shelf={shelf}>
        {(card) =>
          'set' in card ? <SetCard set={card.set} /> : <MovieCard movie={card.movie} />
        }
      </TitleShelf>
    </div>
  );
}

function PlayMovie({ movie: { key, watch, versions } }: { movie: Movie }) {
  const { t } = useText();

  return (
    <PlayButton video={{ title: key, episode: null }} watch={watch} versions={versions}>
      {watch.position ? t('play.continue') : t('play.play')}
    </PlayButton>
  );
}
