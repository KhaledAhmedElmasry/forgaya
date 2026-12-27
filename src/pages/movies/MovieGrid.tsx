import type { ReactNode } from 'react';
import { generatePath, Link } from 'react-router';
import type { Movie } from '@/shared/bridge/library';
import type { MovieSet } from '@/shared/library/movieSets';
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

// The browser leaves cards that are out of sight undrawn, so a library of
// thousands scrolls like a small one.
const CARD = '[contain-intrinsic-size:auto_230px] [content-visibility:auto]';

const COVER =
  'flex aspect-2/3 flex-col justify-end rounded-card border border-line bg-surface p-4';

type MovieCardProps = {
  movie: Movie;
};

/** A movie in the shape of its poster. The poster itself comes with TMDB. */
export function MovieCard({ movie }: MovieCardProps) {
  return (
    <li className={CARD}>
      <div className={COVER}>
        <CardTitle>{movie.title}</CardTitle>
        {movie.year !== null && <p className="mt-1 text-info text-sm">{movie.year}</p>}
      </div>
    </li>
  );
}

type SetCardProps = {
  set: MovieSet;
};

/** One card for a whole set. Pressing it shows the movies in it. */
export function SetCard({ set }: SetCardProps) {
  const { t } = useText();
  const count = t('count.movies', { count: set.movies.length });

  return (
    <li className={CARD}>
      <Link
        to={generatePath('/movies/sets/:name', { name: set.name })}
        aria-label={`${set.name} ${count}`}
        draggable={false}
        className="group relative block pt-2.5 pr-2.5"
      >
        <span className="absolute inset-0 bottom-2.5 left-2.5 rounded-card border border-line bg-raised" />
        <span className={`${COVER} relative group-hover:border-main`}>
          <CardTitle>{set.name}</CardTitle>
          <span className="mt-1 text-main text-sm">{count}</span>
        </span>
      </Link>
    </li>
  );
}

function CardTitle({ children }: { children: string }) {
  return (
    <span className="line-clamp-4 font-bold leading-snug wrap-anywhere">{children}</span>
  );
}
