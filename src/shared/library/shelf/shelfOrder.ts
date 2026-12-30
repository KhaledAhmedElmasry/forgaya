import type { MovieCard, Series } from '@/shared/bridge/library';
import { isAllWatched } from '../episodes';
import { linkToTitle } from '../titles';

/** One card of a shelf, and what it is put in order by. */
export type OnShelf<Card> = {
  id: string;
  card: Card;
  addedAt: number;
  year: number | null;
  isWatched: boolean;
  isSet: boolean;
};

export const PARTS = ['all', 'notWatched', 'watched', 'sets'] as const;
export type Part = (typeof PARTS)[number];

export const ORDERS = ['newest', 'name', 'year'] as const;
export type Order = (typeof ORDERS)[number];

/** A set is as new as its newest movie. */
export const moviesOnShelf = (cards: MovieCard[]): OnShelf<MovieCard>[] =>
  cards.map((card) => {
    const movies = 'set' in card ? card.set.movies : [card.movie];
    const years = movies.flatMap(({ year }) => (year === null ? [] : [year]));
    return {
      id: 'set' in card ? card.set.id : card.movie.path,
      card,
      addedAt: Math.max(...movies.map((movie) => movie.addedAt)),
      year: years.length === 0 ? null : Math.max(...years),
      isWatched: movies.every(({ watch }) => watch.watched),
      isSet: 'set' in card,
    };
  });

export const seriesOnShelf = (all: Series[]): OnShelf<Series>[] =>
  all.map((series) => ({
    id: linkToTitle(series.key),
    card: series,
    addedAt: series.addedAt,
    year: series.year,
    isWatched: isAllWatched(series),
    isSet: false,
  }));

const IS_IN: Record<Part, (one: OnShelf<unknown>) => boolean> = {
  all: () => true,
  notWatched: ({ isWatched }) => !isWatched,
  watched: ({ isWatched }) => isWatched,
  sets: ({ isSet }) => isSet,
};

export const partOf = <Card>(shelf: OnShelf<Card>[], part: Part) =>
  shelf.filter(IS_IN[part]);

/** The library comes by name. Those that are the same in an order stay by name. */
export function inOrderOf<Card>(shelf: OnShelf<Card>[], order: Order) {
  switch (order) {
    case 'newest':
      return [...shelf].sort((a, b) => b.addedAt - a.addedAt);
    case 'year':
      return [...shelf].sort((a, b) => (b.year ?? 0) - (a.year ?? 0));
    case 'name':
      return shelf;
  }
}
