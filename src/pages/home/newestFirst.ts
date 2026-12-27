import type { MovieCard, Series } from '@/shared/bridge/library';

/** A set is as new as its newest movie. */
const addedAt = (card: MovieCard) =>
  'set' in card
    ? Math.max(...card.set.movies.map((movie) => movie.addedAt))
    : card.movie.addedAt;

export const newestMovies = (cards: MovieCard[]) =>
  cards
    .map((card) => ({ card, time: addedAt(card) }))
    .sort((a, b) => b.time - a.time)
    .map(({ card }) => card);

export const newestSeries = (series: Series[]) =>
  [...series].sort((a, b) => b.addedAt - a.addedAt);
