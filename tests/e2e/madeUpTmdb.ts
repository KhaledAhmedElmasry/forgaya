/** One title of the made-up TMDB. What is not said here gets a plain answer. */
type MadeUpTitle = {
  id: number;
  name: string;
  /** The day it came out, such as `1999-10-15`. */
  date: string;
  /** The name of a scene in posters.ts. Some titles have no poster. */
  poster: string | null;
  collection?: number;
  /** Only for a series. */
  lastSeason?: number;
};

type MadeUpCollection = {
  id: number;
  name: string;
  poster: string;
};

const LANTERNS = 10;
const TIDES = 20;

/**
 * What TMDB knows about the files of madeUpMedia.ts. None of this exists. TMDB has
 * nothing called `Letters to Nobody` or `Old Riders`, so these stay not found.
 */
const MOVIES: MadeUpTitle[] = [
  { id: 101, name: 'A Thousand Kites', date: '2014-05-09', poster: 'kites-1' },
  { id: 105, name: 'Foggy Harbor', date: '2008-11-21', poster: 'lighthouse-1' },
  { id: 106, name: 'Glass Orchard', date: '2021-09-03', poster: 'orchard-1' },
  { id: 112, name: 'Quiet Engines', date: '1987-02-13', poster: null },
  { id: 115, name: 'The Night Bakery', date: '2023-12-01', poster: 'bakery-1' },
  { id: 118, name: 'Under the Marble Bridge', date: '2012-04-20', poster: 'bridge-1' },

  // The viewer has parts 1, 2 and 4. Part 3 is out, and part 5 is not.
  ...set(LANTERNS, 'lantern', [
    [107, 'Paper Lantern', '2001-03-02'],
    [108, 'Paper Lantern II', '2004-06-18'],
    [109, 'Paper Lantern: The Long Night', '2006-10-27'],
    [110, 'Paper Lantern Returns', '2009-08-14'],
    [111, 'Paper Lantern: First Light', '2999-01-01'],
  ]),

  // The viewer has only the first.
  ...set(TIDES, 'tide', [
    [102, 'Copper Tide', '1999-10-15'],
    [103, 'Copper Tide Rising', '2003-07-04'],
    [104, 'Copper Tide: The Last Wave', '2008-01-25'],
  ]),

  // The file says 1995, so each of these is one year away.
  { id: 116, name: 'Twelve Violins', date: '1994-04-08', poster: 'strings-1' },
  { id: 117, name: 'Twelve Violins', date: '1996-09-13', poster: 'strings-2' },

  // The first has the name of the file, but the second is what the viewer has.
  { id: 113, name: 'The Last Ferry', date: '2019-03-15', poster: 'ferry-1' },
  { id: 114, name: 'The Last Ferry to Morning', date: '2019-11-08', poster: 'ferry-2' },

  // The file calls it `Letters to Nobody`.
  { id: 119, name: 'Letters for Nobody', date: '2017-02-10', poster: 'letters-1' },
];

const SERIES: MadeUpTitle[] = [
  // The viewer has two seasons, so it can not be the first of these.
  {
    id: 201,
    name: 'Northern Lights',
    date: '1988-01-05',
    poster: 'aurora-2',
    lastSeason: 1,
  },
  {
    id: 202,
    name: 'Northern Lights',
    date: '2015-09-20',
    poster: 'aurora-1',
    lastSeason: 3,
  },
  {
    id: 203,
    name: 'The Clockmakers',
    date: '2018-10-01',
    poster: 'clock-1',
    lastSeason: 1,
  },
  { id: 204, name: 'Tide Pool', date: '2020-06-12', poster: 'pool-1', lastSeason: 1 },
];

const COLLECTIONS: MadeUpCollection[] = [
  { id: LANTERNS, name: 'Paper Lantern Collection', poster: 'lantern-5' },
  { id: TIDES, name: 'Copper Tide Collection', poster: 'tide-2' },
];

function set(
  collection: number,
  scene: string,
  parts: [id: number, name: string, date: string][],
): MadeUpTitle[] {
  return parts.map(([id, name, date], index) => {
    return { id, name, date, poster: `${scene}-${index + 1}`, collection };
  });
}

/** The answer to a question such as `search/movie`, or `null` if there is none. */
export function answerOf(path: string, words: URLSearchParams): object | null {
  const [kind = '', id = ''] = path.split('/');
  switch (kind) {
    case 'authentication':
      return { success: true, status_code: 1, status_message: 'Success.' };
    case 'search':
      return search(id, words);
    case 'movie':
      return details(MOVIES, id, movie);
    case 'tv':
      return details(SERIES, id, series);
    case 'collection':
      return collection(id);
    default:
      return null;
  }
}

function search(kind: string, words: URLSearchParams) {
  const query = (words.get('query') ?? '').toLowerCase().split(/\s+/);
  const year = words.get('year') ?? words.get('first_air_date_year') ?? '';
  const hasAll = ({ name, date }: MadeUpTitle) => {
    const own = name.toLowerCase().split(/[\s:]+/);
    return date.startsWith(year) && query.every((word) => own.includes(word));
  };

  const results =
    kind === 'movie'
      ? MOVIES.filter(hasAll).map(movie)
      : SERIES.filter(hasAll).map(series);
  return { page: 1, results, total_pages: 1, total_results: results.length };
}

/** A search leaves out what is added here. */
function details(
  titles: MadeUpTitle[],
  id: string,
  about: (title: MadeUpTitle) => object,
) {
  const title = titles.find((title) => title.id === Number(id));
  if (title === undefined) {
    return null;
  }

  const set = COLLECTIONS.find(({ id }) => id === title.collection);
  return {
    ...about(title),
    alternative_titles: titles === MOVIES ? { titles: [] } : { results: [] },
    ...(titles === MOVIES
      ? { belongs_to_collection: set ? { id: set.id, name: set.name } : null }
      : { seasons: seasons(title) }),
  };
}

function collection(id: string) {
  const set = COLLECTIONS.find((set) => set.id === Number(id));
  if (set === undefined) {
    return null;
  }
  const parts = MOVIES.filter((title) => title.collection === set.id).map(movie);
  // TMDB gives the parts in no useful order, so the app has to sort them.
  return { ...set, poster_path: address(set.poster), parts: parts.reverse() };
}

const movie = (title: MadeUpTitle) => ({
  ...shared(title),
  title: title.name,
  original_title: title.name,
  release_date: title.date,
});

const series = (title: MadeUpTitle) => ({
  ...shared(title),
  name: title.name,
  original_name: title.name,
  first_air_date: title.date,
});

const shared = ({ id, poster }: MadeUpTitle) => ({
  id,
  poster_path: address(poster),
  vote_count: 300,
});

const seasons = ({ lastSeason = 0 }: MadeUpTitle) =>
  Array.from({ length: lastSeason }, (_, index) => ({ season_number: index + 1 }));

const address = (poster: string | null) => poster && `/${poster}.png`;
