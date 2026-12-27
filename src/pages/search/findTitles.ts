import type { Library, Movie, MovieSet, Series } from '@/shared/bridge/library';

/** Something the search can find. */
export type Found = { movie: Movie } | { set: MovieSet } | { series: Series };

type Entry = {
  found: Found;
  /** The real name, and the one in the files. */
  names: string[];
};

/** All the names of a library, ready to be compared with what is typed. */
export type NameList = Entry[];

export function listNames({ movies, series }: Library): NameList {
  const namesOf = ({ title, fileTitle }: Movie | Series) => [
    ...new Set([plain(title), plain(fileTitle)]),
  ];
  const ofMovie = (movie: Movie): Entry => ({ found: { movie }, names: namesOf(movie) });

  return [
    ...movies.flatMap((card) =>
      'set' in card
        ? [
            { found: { set: card.set }, names: [plain(card.set.name)] },
            ...card.set.movies.map(ofMovie),
          ]
        : [ofMovie(card.movie)],
    ),
    ...series.map((one) => ({ found: { series: one }, names: namesOf(one) })),
  ];
}

/**
 * Finds the names that have every typed word in them. Names that start with the words
 * come first, then those where a word starts with them, then the rest.
 */
export function findTitles(list: NameList, typed: string): Found[] {
  const text = plain(typed);
  const words = text.split(' ');
  if (text === '') {
    return [];
  }

  const closeness = (name: string) => {
    if (!words.every((word) => name.includes(word))) {
      return null;
    }
    if (name.startsWith(text)) {
      return 0;
    }
    return ` ${name}`.includes(` ${text}`) ? 1 : 2;
  };

  return list
    .flatMap(({ found, names }) => {
      const close = names.map(closeness).filter((rank) => rank !== null);
      return close.length > 0 ? [{ found, rank: Math.min(...close) }] : [];
    })
    .sort((a, b) => a.rank - b.rank)
    .map(({ found }) => found);
}

const MARKS = /\p{M}|['’]/gu;
const SIGNS = /[^\p{L}\p{N}]+/gu;

/** Leaves out accents, big letters and signs, so that nobody has to type them. */
function plain(name: string) {
  const letters = name.normalize('NFKD').replace(MARKS, '').toLowerCase();
  const words = letters.replace(SIGNS, ' ').trim();
  // A name can also be signs alone, as `$`.
  return words === '' ? letters.trim() : words;
}
