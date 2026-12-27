# Progress

Last updated: 27 December 2026

**Now:** phase 1 is built and waits for the owner to try it on their PC.
**Next:** phase 2, on the owner’s word.

## Phases

| #   | Phase      | What it brings                                                                                    | State                       |
| --- | ---------- | ------------------------------------------------------------------------------------------------- | --------------------------- |
| 1   | Foundation | The repo, the docs, the CI/CD files, an empty app in the approved design, the VLC trial           | Waiting for the owner’s try |
| 2   | Scanning   | Choosing folders, then finding movies, series, seasons, episodes and subtitles                    | Not started                 |
| 3   | Matching   | TMDB names and posters, saved data, the “Needs your help” list                                    | Not started                 |
| 4   | Library    | The home, movies, series, search and settings screens                                             | Not started                 |
| 5   | Playing    | VLC, saved minutes, resume, Continue watching                                                     | Not started                 |
| 6   | TrackIt    | The TrackIt pull request, accounts and sync                                                       | Not started                 |
| 7   | Version 1  | A full check of every feature and button, CI/CD switched on, the installer, the merge into `main` | Not started                 |

A phase is finished when its tests pass **and** it works when the owner tries it on their PC.

## Phase 1

| Piece                                                              | State                                                               |
| ------------------------------------------------------------------ | ------------------------------------------------------------------- |
| Core rule: position and the 90% rule                               | Tested                                                              |
| Following a player until it closes                                 | Tested                                                              |
| VLC: open, resume, read the position, close at the end             | Tested with the real VLC 3.0.20 on Linux. **Not proven on Windows** |
| VLC trial program for Windows                                      | Built. **Not run on Windows yet**                                   |
| Empty app: window, sidebar, Home, Movies, Series, Search, Settings | Tested in the real window on Linux. **Not proven on Windows**       |
| Windows installer, made on Linux                                   | Built. **Not run on Windows yet**                                   |
| CI/CD files                                                        | Written, switched off, never run                                    |

### Waiting for the owner

- [ ] Install the app and open the five pages
- [ ] Run the VLC trial and send the result

## Decided by the owner

| Topic          | Decision                                                                                                      |
| -------------- | ------------------------------------------------------------------------------------------------------------- |
| App            | Rust for the work, React for the screens, joined by Tauri 2                                                   |
| Player         | VLC only in version 1, built so others can be added                                                           |
| Finding titles | Fixed rules in Rust, no AI, checked against TMDB                                                              |
| TMDB key       | Each user enters their own free key                                                                           |
| Account        | Optional. The same account and database as TrackIt, created in either place, always through TrackIt’s website |
| Watched        | At 90% of the video                                                                                           |
| Language       | English only, with text kept apart so Arabic can be added                                                     |
| Look           | Deep water palette, floating sidebar, Inter. Dark only in version 1                                           |
| Work           | Tests first. Feature branches by pull request into `develop`, then `main` for a release                       |
| CI/CD          | Written early, switched off until version 1 is finished, runs on the owner’s PC                               |
| License        | Chosen later. All rights reserved until then                                                                  |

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
15. Version 1 is updated by running a new installer. Automatic updates come later.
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

- **Phase 3:** TMDB is free for non-commercial use, with credit in the About section. Warning
  and danger colors are not approved yet, so ask before using them.
- **Phase 5:** check that VLC still plays the same file before saving its position. See
  [docs/architecture.md](docs/architecture.md).
- **Phase 6:** TrackIt is `KhaledAhmedElmasry/TrackIt`, a Next.js site with MongoDB Atlas. Its
  “watched” call is a switch, so sending it twice marks a title unwatched. It needs a call that
  can be repeated safely, a login for the app, a place for minutes, and a way to ask what
  changed. The owner also wants to fix other problems in TrackIt then and give it this design:
  ask for that list.
