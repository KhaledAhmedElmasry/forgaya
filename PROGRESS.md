# Progress

Last updated: 27 December 2026

**Now:** phase 3 is built, as version 0.3.0, and waits for the owner to try it on their PC.
**Next:** phase 4, on the owner’s word.

## Phases

| #   | Phase      | What it brings                                                                                                       | State                       |
| --- | ---------- | -------------------------------------------------------------------------------------------------------------------- | --------------------------- |
| 1   | Foundation | The repo, the docs, the CI/CD files, an empty app in the approved design, the VLC trial                              | Done, 27 December 2026      |
| 2   | Scanning   | Choosing folders, then finding movies, series, seasons, episodes and subtitles                                       | Done, 27 December 2026      |
| 3   | Matching   | TMDB names and posters, the missing parts of movie sets, saved data, the “Needs your help” list                      | Waiting for the owner’s try |
| 4   | Library    | The home, movies, series, search and settings screens, with the names, pictures and descriptions of episodes         | Not started                 |
| 5   | Playing    | VLC, saved minutes, resume, Continue watching                                                                        | Not started                 |
| 6   | TrackIt    | The TrackIt pull request, accounts and sync                                                                          | Not started                 |
| 7   | Version 1  | A full check of every feature and button, CI/CD switched on, automatic updates, the installer, the merge into `main` | Not started                 |

A phase is finished when its tests pass **and** it works when the owner tries it on their PC.

## Phase 3

| Piece                                                                       | State                                                                                                  |
| --------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| Deciding which TMDB title a movie or series is                              | Tested with made-up titles. The rules are in [docs/tmdb.md](docs/tmdb.md)                              |
| Asking TMDB for names, posters and sets                                     | Tested against made-up answers in the shape of TMDB’s documentation. **The real TMDB was never asked** |
| Saving them, and showing them without the internet                          | Tested with real files and a real SQLite file on Linux. **Not proven on Windows**                      |
| Movie sets, with “You don’t have this part”                                 | Tested with made-up sets, also in the real window on Linux                                             |
| “Needs your help”: searching TMDB, picking a title, keeping the file’s name | Tested with made-up answers, also in the real window on Linux                                          |
| The TMDB key: typing, checking, changing, removing                          | Tested, with the key in memory. The real store was only tried under Wine. **Not proven on Windows**    |
| The credit in About                                                         | There, with TMDB’s logo and the exact words that its terms ask for                                     |

There is no TMDB key in the cloud, and there must never be one in this repository. So these four
have never been tried, and only the owner can prove them:

- The real TMDB, with a real key
- The real posters, on screen
- The real Windows Credential Manager, where the key is kept. Wine only imitates it
- Opening the key page in the browser, from the app on Windows

Not in this phase:

- Names, pictures and descriptions of episodes: phase 4.
- Two files with different names that are the same TMDB title show as two movies: phase 5 joins
  them, together with choosing a version.

### Waiting for the owner

- [ ] Install version 0.3.0 over the old one. The folders should still be there
- [ ] In Settings, open the key page, get a free key and save it
- [ ] Look through Movies and Series for a wrong name or poster
- [ ] Open a set and check the parts it calls missing
- [ ] Go through “Needs your help”
- [ ] Close the app, open it without the internet, and see that the names and posters are there

## Phase 2, finished

The owner tried version 0.2.0 on their Windows PC on 27 December 2026: “All good”.

| Piece                                                                  | State                                                                                               |
| ---------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| Reading names: titles, years, sets, seasons, episodes, subtitles, zips | Tested with made-up names. **Proven on the owner’s PC** with their own library                      |
| Choosing the main folder, then the movies and series folders           | Tested in the real window on Linux. **Proven on the owner’s PC**                                    |
| Saving what was found, and looking only for changes                    | Tested with real files on Linux. The owner did not say whether they tried a change on their PC      |
| A drive that is not connected, or a folder that is locked              | Tested on Linux. The library stays, and the app says what is wrong. Not known to be tried on the PC |
| Movies, sets, series, zipped seasons and unclear files on screen       | Tested in the real window on Linux. **Proven on the owner’s PC**                                    |

### Speed

On the owner’s PC, the scan of their real library, 357 videos, took **0.01 seconds** as Settings
showed it. They did not say whether that was the first scan or a later one, and 0.01 is also the
shortest time the app shows.

Measured on 27 December 2026 in the cloud, on Linux with a fast disk, by `tools/speed`: 2,000
made-up titles, which are 51,772 videos and subtitles.

| Work, without the screens | Time         |
| ------------------------- | ------------ |
| The first scan            | 0.14 seconds |
| A check with nothing new  | 0.10 seconds |
| Opening the saved library | 0.15 seconds |

In the real window, with the same library, Home was ready 0.3 seconds after the page started, and
the 1,499 cards of Movies 0.5 seconds after it. Scrolling was not smooth enough to judge there,
because the cloud has no graphics card. All of this was measured before there were posters.

## Phase 1, finished

The owner tried it on their Windows PC on 27 December 2026.

| Piece                                                  | State                                                                                                 |
| ------------------------------------------------------ | ----------------------------------------------------------------------------------------------------- |
| Core rule: position and the 90% rule                   | Tested                                                                                                |
| VLC: open, resume, read the position, close at the end | Tested with the real VLC on Linux. **Proven on the owner’s PC:** all three checks of the trial passed |
| Empty app and its installer                            | **Proven on the owner’s PC:** it installs and opens                                                   |
| CI/CD files                                            | Written for GitHub’s machines, switched off, never run                                                |

## Decided by the owner

| Topic          | Decision                                                                                                                                                                                                                          |
| -------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| App            | Rust for the work, React for the screens, joined by Tauri 2                                                                                                                                                                       |
| Player         | VLC only in version 1, built so others can be added                                                                                                                                                                               |
| Finding titles | Fixed rules in Rust, no AI, checked against TMDB                                                                                                                                                                                  |
| TMDB key       | Each user enters their own free key in the app. A key is never in the repository, a log or a test                                                                                                                                 |
| Account        | Optional. The same account and database as TrackIt, created in either place, always through TrackIt’s website                                                                                                                     |
| Watched        | At 90% of the video                                                                                                                                                                                                               |
| Language       | English only, with text kept apart so Arabic can be added                                                                                                                                                                         |
| Look           | Deep water palette, floating sidebar, Inter. Dark only in version 1                                                                                                                                                               |
| Work           | Tests first. Feature branches by pull request into `develop`, then `main` for a release                                                                                                                                           |
| CI/CD          | Written early, switched off until version 1 is finished, runs on GitHub’s own machines because the repository is public                                                                                                           |
| Movie sets     | One poster that opens to show the movies of the set that are there. Inside it, Forgaya says which parts are missing. Parts that are not released yet do not count. A single movie of a set also shows as a set with missing parts |
| Zipped seasons | Shown with a note to unzip them. Forgaya never opens a zip                                                                                                                                                                        |
| Logo           | The F of film strip, resume bar and play button. See [docs/design.md](docs/design.md)                                                                                                                                             |
| Copyright      | All rights reserved. Nobody may use the code                                                                                                                                                                                      |
| Repository     | Public, with no secrets in it                                                                                                                                                                                                     |
| Updates        | The app looks for updates when it opens and by a button in Settings, and asks before installing. Every push to `main` is an update                                                                                                |

### Ten choices for the library and for playing

Approved by the owner on 27 December 2026: “All ten are good”.

1. Series shows posters in a grid, as Movies does.
2. Home has Continue watching, then a row of movies and a row of series, the newest files first.
3. Pressing a poster opens the page of the title, with a Play button. It does not start the video.
4. Coming back to Movies lands where the viewer was, not at the top.
5. Going back from a movie of a set leads to the set.
6. Continue in a series plays the episode after the last one watched, even if earlier ones were
   skipped.
7. With two copies of a movie, the viewer picks one when pressing Play. Continue opens the same
   copy again without asking.
8. Pressing Play while VLC is open saves the minute, closes that VLC and opens the new video.
9. Closing Forgaya while VLC plays does not stop the video, and the minutes are still saved.
10. Damaged videos without a length play, with a note that their minutes can not be saved.

### The 16 approved points

1. The screens use TypeScript and Tailwind.
2. A small SQLite database on the PC holds the library and progress.
3. Version 1 is dark only. The light theme comes later.
4. When an episode ends, VLC closes and Forgaya shows the next one with a Play button. It does not
   start by itself.
5. Minutes are saved every 5 seconds on the PC, and to the account every minute and when VLC closes.
6. Marking something watched in TrackIt also marks it in Forgaya. If both changed, the newest change
   wins.
7. A title is added to TrackIt when the viewer starts it, not when it only sits in a folder.
8. Progress made without an account is added to the account at first login.
9. A finished title starts from zero and stays marked as watched.
10. Two copies of one movie share one poster, and the viewer chooses the version when pressing play.
11. A subtitle file beside the video or in its subfolder is given to VLC. Embedded ones are picked
    inside VLC.
12. Forgaya only reads the viewer’s files. It never renames, moves or deletes anything.
13. When a file is removed, the title leaves the library, but its progress is kept in case the file
    returns.
14. Unclear names go to a “Needs your help” list, where the viewer picks the right poster once.
15. ~~Version 1 is updated by running a new installer.~~ Changed by the owner on 27 December:
    automatic updates are part of version 1. See [docs/ci.md](docs/ci.md).
16. Windows 10 and 11, 64-bit.

### What is in the folders

- The user picks a main folder, then which subfolder holds movies and which holds series. The names
  vary, so nothing is guessed from them.
- A movie is either a file directly in the movies folder, or in its own folder beside posters and
  subtitles. Everything but the video and its subtitles is ignored.
- A series is a folder, holding seasons, holding episodes. Names differ between people.
- Everything found is saved. Only what changed is looked at again.

### Speed targets, with 2,000 titles on the owner’s PC

- The library is on screen within 1 second of opening the app.
- A check that finds no changes takes under 2 seconds on an internal drive.
- Scrolling stays smooth, because only the posters in view are loaded.

### Secrets

The TMDB key and the login are kept in Windows’ own password store, never in a file.

## Notes for later phases

- **Every phase:** the warning and danger colors are not approved yet, so ask before using them.
  Phase 3 did without them.
- **Phase 4:** whatever is read from TMDB for episodes follows the same rules as the rest: not older
  than 6 months, and deleted with the key. See [docs/tmdb.md](docs/tmdb.md).
- **Phase 5:** two files with different names can be the same TMDB title. Show them as one, with its
  versions.
- **Phase 5:** check that VLC still plays the same file before saving its position. See
  [docs/architecture.md](docs/architecture.md).
- **Phase 6:** TrackIt is `KhaledAhmedElmasry/TrackIt`, a Next.js site with MongoDB Atlas. Its
  “watched” call is a switch, so sending it twice marks a title unwatched. It needs a call that can
  be repeated safely, a login for the app, a place for minutes, and a way to ask what changed. The
  owner also wants to fix other problems in TrackIt then and give it this design: ask for that list.
- **Phase 5, too:** some damaged or unfinished videos have no length at all, and VLC then reports
  none (seen with a cut AVI). Forgaya cannot tell how far such a video is, so decide with the owner
  what to show.
- **Phase 7:** ask the owner what people may do with the installed app, because the code’s copyright
  allows no use at all. Ship the license texts of the libraries and the Inter font with the
  installer.
- **Phase 7, too:** read TMDB’s terms again before version 1 is out.
