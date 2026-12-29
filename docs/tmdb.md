# TMDB

Real names, pictures, descriptions, episodes and movie sets come from
[TMDB](https://www.themoviedb.org), a free movie database. This file says how Forgaya matches a
title, what it asks and keeps, and which rules of TMDB it follows. The code is in `crates/tmdb`,
`crates/core/src/matching`, `crates/core/src/shelf.rs` and `crates/actions/src/matching`.

**Not proven yet:** the work was done without a key, against made-up answers in the shape of TMDB’s
[documentation](https://developer.themoviedb.org). [PROGRESS.md](../PROGRESS.md) lists what still
has to be tried.

## The key

Every viewer uses their own free key and types it in Settings, under “Names and posters”. TMDB gives
a short “API Key” and a long “API Read Access Token”, and Forgaya takes either one. It asks TMDB
whether the key is accepted before it saves it.

The key is kept in the password store of the system and is sent to nobody but TMDB. **It never goes
in this repository, a log, an error or a test.** The reasons are in
[architecture.md](architecture.md#where-the-key-is).

## How a title is matched

Matching runs after every scan, and after a key is saved. It looks only at titles that still need
something, six at the same time. Each answer is saved at once, so a run that stops halfway goes on
from there the next time. When nothing is new, TMDB is not asked at all.

A run has two parts, because the viewer waits for the names:

1. The names, posters and sets of all titles.
2. Their details: descriptions, wide pictures, and the episodes with their own pictures.

The progress counts the titles of the first part, and adds those of the second once the names are
there.

**Searching** takes as few questions as it can, and ends as soon as one title is sure:

1. Search for the name with the year from the file.
2. Search for the name alone, because a year in a file can be wrong.
3. Open up to four of the results in full. Only there does TMDB give the names used in other
   countries and the number of seasons.

**Deciding** is in `decide.rs`:

1. The name must be the same as the title, the original title, or a name from another country.
   Capitals, signs, accents, the word “and”, and ways to write a number do not matter:
   `Paper Boats Vol 2` is `Paper Boats: Volume Two`.
2. A series that is known to have fewer seasons than the last one in the folder is ruled out. A
   search does not say how many seasons there are, so this counts only for results opened in full.
3. If the file has a year, the title of that year wins. If there is none, one year before or after
   is accepted.
4. If one title is left, that is the match.
5. If several are left, one wins only when **far more people rated it**: at least 100 ratings, and
   at least 20 times as many as each of the others. TMDB has many titles that almost nobody has
   seen, with the name of a known one.
6. In every other case the viewer is asked. Another title is never taken only because it was the
   single result.

| State      | Meaning                                   | Looked up again                         |
| ---------- | ----------------------------------------- | --------------------------------------- |
| `waiting`  | TMDB was not asked yet                    | At the next run                         |
| `sure`     | The rules found it                        | Its details, after 150 days             |
| `picked`   | The viewer chose it                       | Its details, after 150 days             |
| `unsure`   | Something was found, but no title is sure | After 30 days, or when the viewer picks |
| `notFound` | TMDB has nothing with this name           | After 30 days, or when the viewer picks |
| `kept`     | The viewer wants the name of the file     | Never by itself                         |

`unsure` and `notFound` show under “Needs your help”. The page of a title has a search, so the
viewer can also correct a match that the rules were sure about.

The answer is saved for the name and year that were read from the file. It stays when the file moves
to another folder. A title with a new name is looked up as a new one.

## Details and episodes

| For        | What it gets                                                           |
| ---------- | ---------------------------------------------------------------------- |
| A movie    | The description, the wide picture and the minutes                      |
| A series   | The description, the wide picture, and the year it ended if it is over |
| An episode | The title, the description, the picture and the minutes                |

- Only the episodes that are in the viewer’s folders are saved, the specials of season 0 too. A file
  with several episodes gets the details of the first one.
- One question brings a series with up to 20 of its seasons. Only seasons with something new are
  asked for.
- **A new episode or season** in the folders is asked for at the next run. The others keep what they
  have.
- **An episode that TMDB does not know** is saved with nothing but its number, so it is not asked
  for each time. It is asked for again after 30 days, and so is one with no description and no
  picture, because new episodes are often filled in later.
- **Version 0.3.0** saved names and posters only. Those titles are marked as not complete by
  `steps/3_details.sql`. Their names and posters stay on the screen, and the next run asks for each
  title once more.
- What is empty in English stays empty. No other language is asked for.

## Missing seasons and episodes

After its details, a run asks for the whole list of episodes of each series: only their numbers,
names and dates. The page of a series then shows, between the others, what the viewer does not have.

- An episode is **missing** when it is out and no file has it. One with a later date, or with no
  date, does not count. Specials never count.
- A season with no file at all is a **missing season**, and counts as one.
- A season that is only a zip is not missing.
- Nothing is called missing when it could be there: while a video in the folder has no number that
  Forgaya can read, or while another series that still needs help could be the same one.
- Nothing is called missing either when the files have an episode that TMDB does not know, because
  then they are numbered in another way.
- The list is asked for again after 7 days while the series goes on, and after 150 days when it is
  over.

## Missing series of the same universe

TMDB has sets of movies, and nothing like that for series. Its keywords mix story worlds with
making-ofs, podcasts and series that only share a brand. So Forgaya has a list of its own,
`crates/core/src/universes.txt`, with the name and the first year of each series.

- The owner chose **“Same story world”**: a series counts when it tells the same story as the
  others, and not when it only shares a brand, a maker or a guest. The top of the file has the
  rules.
- The page of a series shows the others of its world: those that are there, and those that are
  missing. One that is not out yet, or that TMDB does not have, does not show.
- A run searches TMDB for each series of a world by name and year, once the viewer has one of them,
  and again after 30 days. The answer has to have the same name and year, so a mistake in the list
  shows nothing, and never a wrong series.
- Nothing is called missing that a file without a match could be.
- **To add a series or a world,** add a line to the file. It reaches the viewers with the next
  version of the app, which asks TMDB again at once when a world has another number of series.

The names of the Marvel world were compared with TMDB’s own page on 29 December 2026. The others
were written down without that, so some may not show yet.

## Movie sets

- Movies of the same TMDB set share one card, wherever their files are.
- A part is **missing** when it is out and none of the viewer’s movies is matched to it. A part with
  a later date, or with no date, does not count.
- One movie of a set also shows as a set with missing parts. If no other part is out, it is a plain
  movie.
- Nothing is called missing while it could be there: while a movie in the set, or a movie with the
  name of the set in its title, still waits for TMDB or for the viewer’s help.
- A special that TMDB leaves out of the set stays in it, if it is in the same folder and the name of
  the set is in the name of the folder or the movie.
- A folder of several movies is a set of its own only while one of them is not known to TMDB and
  none of them belongs to a TMDB set. So a folder such as “Comedy” comes apart once its movies are
  known.

## What Forgaya asks

| Address                                               | For                                                            |
| ----------------------------------------------------- | -------------------------------------------------------------- |
| `api.themoviedb.org/3/authentication`                 | Whether the key is accepted                                    |
| `…/search/tv` with a year                             | Each series of a story world the viewer has a series of        |
| `…/search/movie`, `…/search/tv`                       | Titles with this name, and year if there is one                |
| `…/movie/{id}`, `…/tv/{id}` with `alternative_titles` | One title in full                                              |
| `…/tv/{id}` with `season/1`, `season/2` and so on     | A series with its episodes, 20 seasons at most                 |
| `…/tv/{id}` with `season/1` to `season/20`            | The list of all episodes. Later seasons take one more question |
| `…/collection/{id}`                                   | The parts of a movie set                                       |
| `image.tmdb.org/t/p/w342`                             | A poster, without the key                                      |
| `image.tmdb.org/t/p/w1280`                            | A wide picture, without the key                                |
| `image.tmdb.org/t/p/w300`                             | The picture of an episode, without the key                     |

TMDB gets the name and year read from a file, or the words the viewer typed. It never gets the path
of a file. Names are asked for in English.

TMDB may compress its answers, because the seasons of a series are long. The same picture is never
kept in two sizes.

A run leaves 40 milliseconds between questions, which is 25 a second at most. Pictures come from
another address and are not counted in that. When TMDB says it is busy, everything in the run waits
as long as TMDB asks. A question that would wait longer than 10 seconds in all is given up as “TMDB
can not be reached”, and the next run goes on from there.

One picture that can not be had does not stop the rest, and the next run asks for it again. After 10
in a row the run ends, because then there is no internet.

## What is kept

| What                                                                                      | Where                          | When the key is removed |
| ----------------------------------------------------------------------------------------- | ------------------------------ | ----------------------- |
| Names, years, sets and their parts                                                        | `forgaya.db`                   | Deleted                 |
| Descriptions, minutes, episodes the lists of all episodes, and the series of story worlds | `forgaya.db`                   | Deleted                 |
| Posters, wide pictures and pictures of episodes                                           | The `posters` folder beside it | Deleted                 |
| The titles that the viewer picked, and the file names they kept                           | `forgaya.db`                   | Stays, for the next key |
| The matches that the rules made                                                           | `forgaya.db`                   | Removed                 |

Everything found still shows without the internet.

Each title, set and episode has the time when it was read. The age of a picture is the time of its
file. So a picture is read again, or removed, when it is too old itself, whatever it belongs to. A
picture that nothing shows goes at the first scan after the app opens.

## TMDB’s rules

From the [API terms](https://www.themoviedb.org/api-terms-of-use), last updated on 20 October 2023
and read again on 29 December 2026, for version 1: nothing changed.

| Rule                                              | What Forgaya does                                                                                                                                   |
| ------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| Free for non-commercial use only                  | It sells nothing and shows no ads. Before that ever changes, an agreement with TMDB is needed                                                       |
| Nothing is kept for longer than 6 months          | Reads again after 150 days. What is 180 days old is forgotten at the first scan after the app opens                                                 |
| Show the TMDB logo, less prominent than one’s own | It is in About, smaller than the logo of Forgaya                                                                                                    |
| Show the notice                                   | It is beside the logo, word for word: “This application uses TMDB and the TMDB APIs but is not endorsed, certified, or otherwise approved by TMDB.” |
| Who stops using it deletes what came from it      | “Remove key” deletes the names, sets, details and pictures                                                                                          |
| About 40 questions a second                       | 25 at most in a run. A search or a pick by the viewer adds one or two                                                                               |

`src/shared/assets/tmdb-logo.png` is TMDB’s own approved logo. Never change or recolor it. It is the
one picture that does not follow the palette.

## Not yet

- Two files with different names that are the same TMDB title still show as two. They are joined in
  phase 5, together with choosing a version.
