import { Navigate } from 'react-router';
import type { Movie, MovieCard } from '@/shared/bridge/library';
import { Actions } from '@/shared/library/details/Actions';
import { HowFar } from '@/shared/library/details/HowFar';
import { TitleDetails } from '@/shared/library/details/TitleDetails';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { linkToSet, linkToTitle, setWith } from '@/shared/library/titles';
import { useOpenTitle } from '@/shared/library/useOpenTitle';
import { useTimeWords } from '@/shared/library/useTimeWords';
import { WayBack } from '@/shared/library/WayBack';
import { MarkButton } from '@/shared/playing/MarkButton';
import { PlayButton } from '@/shared/playing/PlayButton';
import { useText } from '@/shared/text';

/** What a movie is, how far the viewer is with it, and the button that plays it. */
export function MovieTitlePage() {
  const library = useSavedLibrary();
  const { title: movie, movedTo } = useOpenTitle('movie');

  if (movie === undefined) {
    return null;
  }
  if (!library || movie === null || !('path' in movie)) {
    return <Navigate to={movedTo ? linkToTitle(movedTo.key) : '/movies'} replace />;
  }
  return <MovieDetails movie={movie} shelf={library.movies} />;
}

type MovieDetailsProps = {
  movie: Movie;
  shelf: MovieCard[];
};

function MovieDetails({ movie, shelf }: MovieDetailsProps) {
  const { t } = useText();
  const time = useTimeWords();
  const { key, year, minutes, watch, versions } = movie;
  const { position } = watch;
  const video = { title: key, episode: null };
  const facts = [year, minutes && time.length(minutes)].filter(Boolean).join(', ');

  return (
    <TitleDetails
      title={movie}
      facts={facts}
      back={<Above movie={movie} shelf={shelf} />}
    >
      {position && (
        <HowFar done={position.seconds} all={position.length}>
          {time.left(position)}
        </HowFar>
      )}
      <Actions>
        <PlayButton video={video} watch={watch} versions={versions}>
          {position ? t('play.continue') : t('play.play')}
        </PlayButton>
        <MarkButton videos={[video]} watched={watch.watched} />
      </Actions>
    </TitleDetails>
  );
}

/** A movie of a set has no card of its own on the shelf, only in the set. */
function Above({ movie, shelf }: MovieDetailsProps) {
  const { t } = useText();
  const set = setWith(shelf, movie);

  return set ? (
    <WayBack to={linkToSet(set)}>{set.name}</WayBack>
  ) : (
    <WayBack to="/movies">{t('movies.all')}</WayBack>
  );
}
