/** One title of the made-up TMDB. What is not said here gets a plain answer. */
type MadeUpTitle = {
  id: number;
  name: string;
  /** The day it came out, such as `1999-10-15`. */
  date: string;
  /** The name of a scene in posters.ts. Some titles have no poster. */
  poster: string | null;
  collection?: number;
  /** What it is about. TMDB does not know that about every title. */
  about?: string;
  /** The name of a scene in widePictures.ts. */
  wide?: string;
  /** Only for a movie. */
  minutes?: number;
  /** Only for a series. */
  lastSeason?: number;
  /** Only for a series that is over. */
  ended?: string;
  /** The names of the episodes that TMDB knows, from season 1 on. */
  episodes?: string[][];
  /** The season that did not come out yet. */
  toCome?: number;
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
  {
    id: 101,
    name: 'A Thousand Kites',
    date: '2014-05-09',
    poster: 'kites-1',
    wide: 'mountains-1',
    minutes: 104,
    about:
      'Every spring a village flies a kite for each person who left it. This year one of them comes back to count.',
  },
  {
    id: 105,
    name: 'Foggy Harbor',
    date: '2008-11-21',
    poster: 'lighthouse-1',
    wide: 'columns-2',
    minutes: 97,
    about: 'A lighthouse keeper hears a ship that nobody else can hear.',
  },
  {
    id: 106,
    name: 'Glass Orchard',
    date: '2021-09-03',
    poster: 'orchard-1',
    wide: 'rings-4',
    minutes: 121,
    about:
      'Two sisters inherit an orchard where the fruit is made of glass, and only one of them wants to keep it.',
  },
  { id: 112, name: 'Quiet Engines', date: '1987-02-13', poster: null },
  { id: 115, name: 'The Night Bakery', date: '2023-12-01', poster: 'bakery-1' },
  { id: 118, name: 'Under the Marble Bridge', date: '2012-04-20', poster: 'bridge-1' },

  // The viewer has parts 1, 2 and 4. Part 3 is out, and part 5 is not.
  ...set(LANTERNS, 'lantern', [
    [107, 'Paper Lantern', '2001-03-02', 'A girl follows one lantern down the river.'],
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
    wide: 'mountains-5',
    lastSeason: 3,
    ended: '2019-11-24',
    about:
      'The crew of a small weather station at the edge of the ice counts the lights each night, until one night there are too many.',
    episodes: [
      [
        'The First Watch',
        'Snow Blind',
        'A Lamp in the Window',
        'What the Radio Said',
        'Thin Ice',
        'The Long Way Around the Frozen Bay, and What Was Waiting on the Other Side',
        'Two Suns',
        'Morning, Finally',
      ],
      ['Slack Water', 'The Map Room', 'Nobody’s Birthday', 'Green', 'Salt', 'The Count'],
    ],
  },
  {
    id: 203,
    name: 'The Clockmakers',
    date: '2018-10-01',
    poster: 'clock-1',
    wide: 'rings-3',
    lastSeason: 1,
    about: 'Three watchmakers share one street, one cat and one very old secret.',
    // The viewer has ten, so TMDB does not know the last of them.
    episodes: [
      [
        ...['Tick', 'The Spare Key', 'Half Past', 'Cat’s Hour', 'Winding'],
        ...['The Apprentice', 'Rust', 'A Quarter to Nothing', 'Tock'],
      ],
    ],
  },
  { id: 204, name: 'Tide Pool', date: '2020-06-12', poster: 'pool-1', lastSeason: 1 },
  // Only missing.e2e.ts has files of it. Its fourth season is still to come.
  {
    id: 205,
    name: 'Night Ferry Radio',
    date: '2016-03-04',
    poster: 'ferry-1',
    wide: 'waves-205',
    lastSeason: 4,
    about: 'A ferry has a radio station on board, and one listener who is never on land.',
    episodes: [
      ['On Air', 'Dead Calm', 'Request Hour', 'The Other Frequency', 'Sign Off'],
      ['Static', 'Low Water', 'The Long Song'],
      ['Harbor Lights', 'Last Boat'],
      ['Return'],
    ],
    toCome: 4,
  },
];

const COLLECTIONS: MadeUpCollection[] = [
  { id: LANTERNS, name: 'Paper Lantern Collection', poster: 'lantern-5' },
  { id: TIDES, name: 'Copper Tide Collection', poster: 'tide-2' },
];

function set(
  collection: number,
  scene: string,
  parts: [id: number, name: string, date: string, about?: string][],
): MadeUpTitle[] {
  return parts.map(([id, name, date, about], index) => ({
    ...{ id, name, date, about, collection },
    poster: `${scene}-${index + 1}`,
    wide: `waves-${id}`,
    minutes: 90 + index * 7,
  }));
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
      return seriesWithSeasons(id, words);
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
      ? {
          belongs_to_collection: set ? { id: set.id, name: set.name } : null,
          runtime: title.minutes ?? 0,
        }
      : {
          seasons: seasons(title),
          status: title.ended ? 'Ended' : 'Returning Series',
          last_air_date: title.ended ?? '2024-02-02',
        }),
  };
}

/** TMDB adds no more than this to one answer. */
const MOST_ADDED = 20;

/** A series, with the seasons that were asked for as `season/1,season/2`. */
function seriesWithSeasons(id: string, words: URLSearchParams) {
  const answer = details(SERIES, id, series);
  const title = SERIES.find((title) => title.id === Number(id));
  const added = (words.get('append_to_response') ?? '').split(',').slice(0, MOST_ADDED);

  return (
    answer && {
      ...answer,
      ...Object.fromEntries(
        added.flatMap((name) => {
          const number = Number(/^season\/(\d+)$/.exec(name)?.[1]);
          const names = title?.episodes?.[number - 1];
          return names ? [[name, season(number, names, number === title?.toCome)]] : [];
        }),
      ),
    }
  );
}

const SCENES = ['mountains', 'columns', 'waves', 'rings'];

/** What happens in the episodes: a line, more than two lines, or nothing at all. */
const STORIES = [
  'The new keeper counts the lights alone for the first time, and writes down one more than the book allows.',
  'A storm takes the road, the radio and every window on the north side. Six people share one room, one stove and a list of who went out last, and nobody can agree on the last name. By the time the wind drops there are seven cups on the table.',
  'Someone has left a lamp burning in the empty station across the bay.',
  'It answers before anyone has asked.',
  'The ice is ten centimeters thinner than the chart says.',
  'It is three days on foot. On the second one they find their own tracks, going the other way, and decide not to talk about it until everyone is home.',
  '',
];

const season = (number: number, names: string[], isToCome: boolean) => ({
  season_number: number,
  episodes: names.map((name, index) => ({
    season_number: number,
    episode_number: index + 1,
    air_date: isToCome ? '2999-01-01' : '2016-03-04',
    name,
    overview: STORIES[index % STORIES.length],
    // Nobody has added a picture or the minutes of the fifth yet.
    runtime: index === 4 ? null : 42 + ((index * 5 + number) % 11),
    still_path: index === 4 ? null : `/${SCENES[index % 4]}-${number * 7 + index}.png`,
  })),
});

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

const shared = ({ id, poster, wide, about }: MadeUpTitle) => ({
  id,
  poster_path: address(poster),
  backdrop_path: address(wide ?? null),
  overview: about ?? '',
  vote_count: 300,
});

const seasons = ({ lastSeason = 0 }: MadeUpTitle) =>
  Array.from({ length: lastSeason }, (_, index) => ({ season_number: index + 1 }));

const address = (picture: string | null) => picture && `/${picture}.png`;
