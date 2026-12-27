import { type ReactNode, useId } from 'react';
import { Link } from 'react-router';
import type { MissingPart, Movie, MovieSet } from '@/shared/bridge/library';
import { Poster } from '@/shared/library/Poster';
import { linkToSet, linkToTitle, needsHelp } from '@/shared/library/titles';
import { useText } from '@/shared/text';

type MovieGridProps = {
  children: ReactNode;
};

export function MovieGrid({ children }: MovieGridProps) {
  return (
    <ul className="grid grid-cols-[repeat(auto-fill,minmax(150px,1fr))] gap-6">
      {children}
    </ul>
  );
}

const COVER = 'block overflow-hidden rounded-card border border-line bg-surface';

type MovieCardProps = {
  movie: Movie;
};

export function MovieCard({ movie }: MovieCardProps) {
  const helpId = useId();
  const { key, title, year, poster } = movie;

  return (
    <li>
      <Link
        to={linkToTitle(key)}
        aria-label={year === null ? title : `${title} ${year}`}
        aria-describedby={needsHelp(movie) ? helpId : undefined}
        draggable={false}
        className="group block"
      >
        <span className={`${COVER} aspect-2/3 group-hover:border-main`}>
          <Poster file={poster} icon="movies" />
        </span>
        <Caption title={title}>{year}</Caption>
        {needsHelp(movie) && <HelpNote id={helpId} />}
      </Link>
    </li>
  );
}

type SetCardProps = {
  set: MovieSet;
};

/** One card for a whole set. Pressing it shows the movies in it. */
export function SetCard({ set }: SetCardProps) {
  const helpId = useId();
  const holds = useHolds()(set);
  const asksForHelp = set.movies.some(needsHelp);

  return (
    <li>
      <Link
        to={linkToSet(set)}
        aria-label={`${set.name} ${holds}`}
        aria-describedby={asksForHelp ? helpId : undefined}
        draggable={false}
        className="group block"
      >
        <span className="relative block aspect-2/3">
          <span className="absolute inset-0 bottom-2.5 left-2.5 rounded-card border border-line bg-raised" />
          <span
            className={`${COVER} absolute inset-0 top-2.5 right-2.5 group-hover:border-main`}
          >
            <Poster file={set.poster ?? set.movies[0]?.poster ?? null} icon="movies" />
          </span>
        </span>
        <Caption title={set.name}>{holds}</Caption>
        {asksForHelp && <HelpNote id={helpId} />}
      </Link>
    </li>
  );
}

/** The card has a name of its own, so a screen reader hears this by its `id`. */
function HelpNote({ id }: { id: string }) {
  const { t } = useText();

  return (
    <span id={id} className="block text-main text-sm">
      {t('help.needs')}
    </span>
  );
}

/** `2 movies, 1 part missing`. */
export function useHolds() {
  const { t } = useText();

  return ({ movies, missing }: MovieSet) =>
    missing.length === 0
      ? t('count.movies', { count: movies.length })
      : t('movies.holdsMissing', { movies: movies.length, missing: missing.length });
}

type MissingCardProps = {
  part: MissingPart;
};

/** A part of a set that the viewer does not have. There is nothing to press. */
export function MissingCard({ part }: MissingCardProps) {
  const { t } = useText();

  return (
    <li>
      <span className="block aspect-2/3 overflow-hidden rounded-card border border-info border-dashed">
        <span className="block size-full opacity-35">
          <Poster file={part.poster} icon="movies" />
        </span>
      </span>
      <Caption title={part.title}>{part.year}</Caption>
      <span className="block text-main text-sm">{t('movies.missingPart')}</span>
    </li>
  );
}

type CaptionProps = {
  title: string;
  children: ReactNode;
};

function Caption({ title, children }: CaptionProps) {
  return (
    <>
      <span className="mt-2.5 line-clamp-2 font-bold leading-snug wrap-anywhere">
        {title}
      </span>
      {children !== null && (
        <span className="mt-0.5 block text-info text-sm">{children}</span>
      )}
    </>
  );
}
