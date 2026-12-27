import type { Movie } from '@/shared/bridge/library';

export type MovieSet = {
  name: string;
  movies: Movie[];
};

export type MovieCard = { movie: Movie } | { set: MovieSet };

/** Puts the movies of a set together, where its first movie is in the list. */
export function toCards(movies: Movie[]): MovieCard[] {
  const cards: MovieCard[] = [];
  const sets = new Map<string, MovieSet>();

  for (const movie of movies) {
    if (movie.collection === null) {
      cards.push({ movie });
      continue;
    }

    const known = sets.get(movie.collection);
    if (known) {
      known.movies.push(movie);
    } else {
      const set = { name: movie.collection, movies: [movie] };
      sets.set(set.name, set);
      cards.push({ set });
    }
  }

  return cards;
}

/** The movies of a set, oldest first. Those without a year come last. */
export function moviesOfSet(movies: Movie[], name: string): Movie[] {
  return movies
    .filter((movie) => movie.collection === name)
    .sort((a, b) => (a.year ?? Number.MAX_VALUE) - (b.year ?? Number.MAX_VALUE));
}
