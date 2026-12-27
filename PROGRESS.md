# Progress

Last updated: 27 December 2026

**Now:** phases 4 and 5 are built together, as version 0.5.0, and wait for the owner to try them on
their PC. **Next:** phase 6, on the owner’s word.

## Phases

| #   | Phase      | What it brings                                                                                                       | State                       |
| --- | ---------- | -------------------------------------------------------------------------------------------------------------------- | --------------------------- |
| 1   | Foundation | The repo, the docs, the CI/CD files, an empty app in the approved design, the VLC trial                              | Done, 27 December 2026      |
| 2   | Scanning   | Choosing folders, then finding movies, series, seasons, episodes and subtitles                                       | Done, 27 December 2026      |
| 3   | Matching   | TMDB names and posters, the missing parts of movie sets, saved data, the “Needs your help” list                      | Done, 27 December 2026      |
| 4   | Library    | The home, movies, series, search and settings screens, with the names, pictures and descriptions of episodes         | Waiting for the owner’s try |
| 5   | Playing    | VLC, saved minutes, resume, Continue watching                                                                        | Waiting for the owner’s try |
| 6   | TrackIt    | The TrackIt pull request, accounts and sync                                                                          | Not started                 |
| 7   | Version 1  | A full check of every feature and button, CI/CD switched on, automatic updates, the installer, the merge into `main` | Not started                 |

A phase is finished when its tests pass **and** it works when the owner tries it on their PC.

## Phases 4 and 5

Built side by side, because the pages and playing need each other. The owner asked for that on 27
December 2026.

| Piece                                                                                    | State                                                                                                           |
| ---------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| Home, Movies, Series, a movie, a series with its episodes, a set, Search, “Wrong title?” | Tested, also in the real window on Linux. **Not proven on Windows**                                             |
| Names, pictures and minutes of episodes, descriptions and wide pictures of titles        | Tested against made-up answers in the shape of TMDB’s documentation. **The real TMDB was not asked**            |
| Opening a video in VLC, saving its minute, going on there                                | Tested with the real VLC 3.0.20 in the real window on Linux. On Windows only the VLC trial of phase 1 is proven |
| The next episode, two copies, one video taking the place of another                      | The same                                                                                                        |
| Closing Forgaya while VLC plays, and opening it again                                    | The same. **Windows hides windows and locks files in its own way, so this is the one to try with care**         |
| Subtitles beside the video                                                               | The same, with made-up subtitles                                                                                |
| Two files that are the same TMDB title                                                   | Shown as one title with two copies. Tested with made-up titles                                                  |
| Data of version 0.3.0                                                                    | Kept. Tested with a database in the shape of 0.3.0. The first start after it asks TMDB for the details once     |

62 tests open the real window, 18 of them with the real VLC. After both phases were joined, four
reviews tried to break them, and about 30 faults were fixed, each with a test where one was
possible.

### Waiting for the owner

- [ ] Install version 0.5.0 over the old one. Folders, key and names should still be there
- [ ] Play a movie, close VLC, and press Continue on Home
- [ ] Let an episode end, or jump near its end and close VLC. The next one should be offered
- [ ] Play something else while VLC is open
- [ ] Close Forgaya while VLC plays, close VLC later, open Forgaya and look at the minute
- [ ] Play a movie of which there are two copies, and one that has subtitles
- [ ] Look through the pages, and say if the bar “Playing in VLC” may stay

### Questions for the owner

None of these stops the work. Each has the smallest answer for now.

| Question                                                                                                                  | Now                                    |
| ------------------------------------------------------------------------------------------------------------------------- | -------------------------------------- |
| Where should the description of an episode show? The approved picture has no place for it, and it can give the story away | It is saved and not shown              |
| VLC asks its own question before a broken AVI. Should Forgaya have VLC repair the index by itself?                        | VLC asks                               |
| Should a video that is marked as watched while it plays stay marked?                                                      | Its minute comes back at the next save |
| When an earlier episode is marked by hand, should Continue go on from there?                                              | Yes, because it was marked last        |
| Should there be a way to take a title out of Continue watching without marking it as watched?                             | No                                     |
| Should marking a whole series ask first? Taking the mark away does not bring the old marks back                           | It does not ask                        |

### Speed

Measured on 27 December 2026 in the cloud, on Linux without a graphics card, with a built app. The
first column is about the size of the owner’s library.

| Work                               | 149 movies, 40 series, 1,500 episodes | 1,999 movies, 200 series, 20,000 episodes |
| ---------------------------------- | ------------------------------------- | ----------------------------------------- |
| The library, from Rust             | 6 ms                                  | 91 ms                                     |
| Home, after the page starts        | 0.26 to 0.34 seconds                  | 0.44 to 0.49 seconds                      |
| Opening Movies again               | 0.06 seconds                          | 0.20 seconds (first opening)              |
| Pressing Play until VLC is started | 13 ms                                 | 123 ms                                    |

Starting the program took about 1.4 seconds until Home was there, most of it before the page begins.
How much of that is the Linux window and the test itself is not known, so the target of 1 second can
only be judged on the owner’s PC. So can smooth scrolling.

## Phase 3, finished

The owner tried version 0.3.0 on their PC on 27 December 2026 and answered “All good, start both”.
They gave no details, so what they did not mention stays open.

| Piece                                                                       | State                                                         |
| --------------------------------------------------------------------------- | ------------------------------------------------------------- |
| Names and posters from the real TMDB, with their own key                    | **Good, in the owner’s words**                                |
| Movie sets, with “You don’t have this part”                                 | Tested with made-up sets, also in the real window on Linux    |
| “Needs your help”: searching TMDB, picking a title, keeping the file’s name | Tested with made-up answers, also in the real window on Linux |
| Showing everything without the internet                                     | Tested on Linux. Not known to be tried on the PC              |
| The key in Windows Credential Manager, also after a restart                 | Tried under Wine. Not known to be tried on the PC             |

There is no TMDB key in the cloud, and there must never be one in this repository. So the real TMDB
is only ever asked on the owner’s PC. The rules for matching are in [docs/tmdb.md](docs/tmdb.md).

## Phase 2, finished

The owner tried version 0.2.0 on their Windows PC on 27 December 2026: “All good”.

| Piece                                                                  | State                                                                                               |
| ---------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| Reading names: titles, years, sets, seasons, episodes, subtitles, zips | Tested with made-up names. **Proven on the owner’s PC** with their own library                      |
| Choosing the main folder, then the movies and series folders           | Tested in the real window on Linux. **Proven on the owner’s PC**                                    |
| Saving what was found, and looking only for changes                    | Tested with real files on Linux. The owner did not say whether they tried a change on their PC      |
| A drive that is not connected, or a folder that is locked              | Tested on Linux. The library stays, and the app says what is wrong. Not known to be tried on the PC |
| Movies, sets, series, zipped seasons and unclear files on screen       | Tested in the real window on Linux. **Proven on the owner’s PC**                                    |

### Speed of scanning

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
7. With two copies of a movie, the viewer picks one when pressing Play. Continue opens the same copy
   again without asking.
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
  Phases 3, 4 and 5 did without them.
- **Phase 6:** TrackIt is `KhaledAhmedElmasry/TrackIt`, a Next.js site with MongoDB Atlas. Its
  “watched” call is a switch, so sending it twice marks a title unwatched. It needs a call that can
  be repeated safely, a login for the app, a place for minutes, and a way to ask what changed. The
  owner also wants to fix other problems in TrackIt then and give it this design: ask for that list.
- **Phase 7:** ask the owner what people may do with the installed app, because the code’s copyright
  allows no use at all. Ship the license texts of the libraries and the Inter font with the
  installer.
- **Phase 7, too:** read TMDB’s terms again before version 1 is out.
