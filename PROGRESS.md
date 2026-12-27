# Progress

Last updated: 27 December 2026

**Now:** phase 2 is built and waits for the owner to try it on their PC.
**Next:** phase 3, on the owner’s word.

## Phases

| #   | Phase      | What it brings                                                                                                       | State                       |
| --- | ---------- | -------------------------------------------------------------------------------------------------------------------- | --------------------------- |
| 1   | Foundation | The repo, the docs, the CI/CD files, an empty app in the approved design, the VLC trial                              | Done, 27 December 2026      |
| 2   | Scanning   | Choosing folders, then finding movies, series, seasons, episodes and subtitles                                       | Waiting for the owner’s try |
| 3   | Matching   | TMDB names and posters, saved data, the “Needs your help” list                                                       | Not started                 |
| 4   | Library    | The home, movies, series, search and settings screens                                                                | Not started                 |
| 5   | Playing    | VLC, saved minutes, resume, Continue watching                                                                        | Not started                 |
| 6   | TrackIt    | The TrackIt pull request, accounts and sync                                                                          | Not started                 |
| 7   | Version 1  | A full check of every feature and button, CI/CD switched on, automatic updates, the installer, the merge into `main` | Not started                 |

A phase is finished when its tests pass **and** it works when the owner tries it on their PC.

## Phase 2

| Piece                                                                  | State                                                                                                                                                   |
| ---------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Reading names: titles, years, sets, seasons, episodes, subtitles, zips | Tested with made-up names. Also run on the names of the owner’s own library, which stay out of this repository: every movie and episode found its place |
| Choosing the main folder, then the movies and series folders           | Tested in the real window on Linux, with the folder window of Linux. **The folder window of Windows is not proven**                                     |
| Saving what was found, and looking only for changes                    | Tested with real files and a real SQLite file on Linux, and as a Windows program under Wine. **Not proven on Windows**                                  |
| A drive that is not connected, or a folder that is locked              | Tested. The library stays, and the app says what is wrong                                                                                               |
| Movies, sets, series, zipped seasons and unclear files on screen       | Tested in the real window on Linux. **Not proven on Windows**                                                                                           |
| Speed                                                                  | Measured on Linux only. See below                                                                                                                       |

The screens are plain on purpose: posters come in phase 3 and the finished pages in phase 4.

### Speed

Measured on 27 December 2026 in the cloud, on Linux with a fast disk, by `tools/speed`: 2,000
made-up titles, which are 51,772 videos and subtitles. **The owner’s PC will give other
numbers**, and Settings shows how long each scan took there.

| Work, without the screens | Time         |
| ------------------------- | ------------ |
| The first scan            | 0.14 seconds |
| A check with nothing new  | 0.10 seconds |
| Opening the saved library | 0.15 seconds |

In the real window, with the same library, Home was ready 0.3 seconds after the page started,
and the 1,499 cards of Movies 0.5 seconds after it. Scrolling was not smooth enough to judge
there, because the cloud has no graphics card: look at it on the owner’s PC.

### Waiting for the owner

- [ ] Install the new version over the old one
- [ ] Choose the real folders, and look through Movies, Series and Settings for anything wrong
- [ ] Add, rename or remove a file, then press “Scan again”
- [ ] Send how long the scan took

## Phase 1, finished

The owner tried it on their Windows PC on 27 December 2026.

| Piece                                                  | State                                                                                                 |
| ------------------------------------------------------ | ----------------------------------------------------------------------------------------------------- |
| Core rule: position and the 90% rule                   | Tested                                                                                                |
| VLC: open, resume, read the position, close at the end | Tested with the real VLC on Linux. **Proven on the owner’s PC:** all three checks of the trial passed |
| Empty app and its installer                            | **Proven on the owner’s PC:** it installs and opens                                                   |
| CI/CD files                                            | Written for GitHub’s machines, switched off, never run                                                |

## Decided by the owner

| Topic          | Decision                                                                                                                                                          |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| App            | Rust for the work, React for the screens, joined by Tauri 2                                                                                                       |
| Player         | VLC only in version 1, built so others can be added                                                                                                               |
| Finding titles | Fixed rules in Rust, no AI, checked against TMDB                                                                                                                  |
| TMDB key       | Each user enters their own free key                                                                                                                               |
| Account        | Optional. The same account and database as TrackIt, created in either place, always through TrackIt’s website                                                     |
| Watched        | At 90% of the video                                                                                                                                               |
| Language       | English only, with text kept apart so Arabic can be added                                                                                                         |
| Look           | Deep water palette, floating sidebar, Inter. Dark only in version 1                                                                                               |
| Work           | Tests first. Feature branches by pull request into `develop`, then `main` for a release                                                                           |
| CI/CD          | Written early, switched off until version 1 is finished, runs on GitHub’s own machines because the repository is public                                           |
| Movie sets     | One poster that opens to show the movies of the set that are there. Inside it, Forgaya says which parts are missing. Parts that are not released yet do not count |
| Zipped seasons | Shown with a note to unzip them. Forgaya never opens a zip                                                                                                        |
| Logo           | The F of film strip, resume bar and play button. See [docs/design.md](docs/design.md)                                                                             |
| Copyright      | All rights reserved. Nobody may use the code                                                                                                                      |
| Repository     | Public, with no secrets in it                                                                                                                                     |
| Updates        | The app looks for updates when it opens and by a button in Settings, and asks before installing. Every push to `main` is an update                                |

### The 16 approved points

1. The screens use TypeScript and Tailwind.
2. A small SQLite database on the PC holds the library and progress.
3. Version 1 is dark only. The light theme comes later.
4. When an episode ends, VLC closes and Forgaya shows the next one with a Play button. It does
   not start by itself.
5. Minutes are saved every 5 seconds on the PC, and to the account every minute and when VLC
   closes.
6. Marking something watched in TrackIt also marks it in Forgaya. If both changed, the newest
   change wins.
7. A title is added to TrackIt when the viewer starts it, not when it only sits in a folder.
8. Progress made without an account is added to the account at first login.
9. A finished title starts from zero and stays marked as watched.
10. Two copies of one movie share one poster, and the viewer chooses the version when pressing
    play.
11. A subtitle file beside the video or in its subfolder is given to VLC. Embedded ones are
    picked inside VLC.
12. Forgaya only reads the viewer’s files. It never renames, moves or deletes anything.
13. When a file is removed, the title leaves the library, but its progress is kept in case the
    file returns.
14. Unclear names go to a “Needs your help” list, where the viewer picks the right poster once.
15. ~~Version 1 is updated by running a new installer.~~ Changed by the owner on 27 December:
    automatic updates are part of version 1. See [docs/ci.md](docs/ci.md).
16. Windows 10 and 11, 64-bit.

### What is in the folders

- The user picks a main folder, then which subfolder holds movies and which holds series. The
  names vary, so nothing is guessed from them.
- A movie is either a file directly in the movies folder, or in its own folder beside posters
  and subtitles. Everything but the video and its subtitles is ignored.
- A series is a folder, holding seasons, holding episodes. Names differ between people.
- Everything found is saved. Only what changed is looked at again.

### Speed targets, with 2,000 titles on the owner’s PC

- The library is on screen within 1 second of opening the app.
- A check that finds no changes takes under 2 seconds on an internal drive.
- Scrolling stays smooth, because only the posters in view are loaded.

### Secrets

The TMDB key and the login are kept in Windows’ own password store, never in a file.

## Notes for later phases

- **Phase 3:** save the TMDB collection of every movie, because phase 4 needs it to say which
  parts of a set are missing. Today a folder with several movies in it is a set. TMDB must
  confirm that, or a folder such as “Comedy” would look like one.
- **Phase 3, too:** TMDB is free for non-commercial use, with credit in the About section. Warning
  and danger colors are not approved yet, so ask before using them.
- **Phase 4:** the missing parts inside a set, which the owner asked for in version 1.
- **Phase 5:** check that VLC still plays the same file before saving its position. See
  [docs/architecture.md](docs/architecture.md).
- **Phase 6:** TrackIt is `KhaledAhmedElmasry/TrackIt`, a Next.js site with MongoDB Atlas. Its
  “watched” call is a switch, so sending it twice marks a title unwatched. It needs a call that
  can be repeated safely, a login for the app, a place for minutes, and a way to ask what
  changed. The owner also wants to fix other problems in TrackIt then and give it this design:
  ask for that list.
- **Phase 5, too:** some damaged or unfinished videos have no length at all, and VLC then
  reports none (seen with a cut AVI). Forgaya cannot tell how far such a video is, so decide
  with the owner what to show.
- **Phase 7:** ask the owner what people may do with the installed app, because the code’s
  copyright allows no use at all. Ship the license texts of the libraries and the Inter font
  with the installer.
