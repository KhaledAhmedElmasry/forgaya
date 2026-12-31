# Progress

Last updated: 31 December 2026

**Now:** phase 7 has started, on the owner’s word of 29 December: “You start working on it now.” The
owner tried 0.9.0 on 30 December: “All good”. On 31 December they asked for a new look, which is in
0.10.0, tried it, and said yes to the pictures of what 0.11.0 changes. They may say stop at any
moment. Its steps are [below](#phase-7). Nothing goes to `main` without a new yes.

## Phases

| #   | Phase      | What it brings                                                                                                       | State                  |
| --- | ---------- | -------------------------------------------------------------------------------------------------------------------- | ---------------------- |
| 1   | Foundation | The repo, the docs, the CI/CD files, an empty app in the approved design, the VLC trial                              | Done, 27 December 2026 |
| 2   | Scanning   | Choosing folders, then finding movies, series, seasons, episodes and subtitles                                       | Done, 27 December 2026 |
| 3   | Matching   | TMDB names and posters, the missing parts of movie sets, saved data, the “Needs your help” list                      | Done, 27 December 2026 |
| 4   | Library    | The home, movies, series, search and settings screens, with the names, pictures and descriptions of episodes         | Done, 27 December 2026 |
| 5   | Playing    | VLC, saved minutes, resume, Continue watching                                                                        | Done, 27 December 2026 |
| 6   | TrackIt    | The TrackIt pull request, accounts and sync                                                                          | Done, 29 December 2026 |
| 7   | Version 1  | A full check of every feature and button, CI/CD switched on, automatic updates, the installer, the merge into `main` | Started                |

A phase is finished when its tests pass **and** it works when the owner tries it on their PC.

## Phase 7

| #   | Step                                                                                                       | State                                                                                                             |
| --- | ---------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| 1   | Automatic updates: looks when it opens, asks first, a button in Settings, a release on each push to `main` | Built. **Needs the owner’s signing key, and is not proven on Windows**                                            |
| 2   | The missing seasons and episodes of a series, as the missing parts of a movie set                          | Built, and tested in the real window on Linux. **Never tried with the real TMDB**                                 |
| 3   | The missing series of the same universe. The owner chose “Same story world”, not all of a brand            | Built, with a list of 87 story worlds, and tested in the real window on Linux. **Never tried with the real TMDB** |
| 4   | A full check of every feature and button, CI on every pull request, version 1                              | Started. Every control of the screens has a test. The owner tried 0.9.0, see below                                |

### After 0.11.0, for the next version

- Found by a test that failed now and then, not by the owner: after a press on the circle of an
  episode, the rows could move a moment later. A second press at the same spot then missed the
  circle and could play the episode. Fixed, and tested in the real window on Linux.

### Version 0.11.0

The owner tried 0.10.0 on their Windows PC on 31 December 2026 and sent pictures of what to fix. It
installs and shows their library there. They turned down the first new pictures of Settings and of
the arrows, and said yes to the second ones: “Yes, build it”. They tried it there on the same
evening: “It all works”. They gave no details.

| Asked for                                                                                            | State                                                                                                                                                            |
| ---------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Settings: “fixt this”, then “put them all in one block”                                              | One card with a row for each thing, and all buttons on one line. Tested in five windows                                                                          |
| Moving between the large pictures: “add something intuitive for it”, then “like Netflix or Apple TV” | Arrows and dots inside the picture, as Apple TV places them. Tested in five windows, also with the keyboard                                                      |
| The bar that scrolls: “make a good one, more intuitive”                                              | The owner likes it on a picture. Our own on every page and list. Looked at in Chromium 158, the engine of the window on Windows, and in the real window on Linux |
| The search in the menu: “Only where needed”                                                          | As before, and its gap on the other pages is closed                                                                                                              |

### Version 0.10.0

What the owner asked for on 31 December 2026. “Real window” means the built app on Linux, with
made-up titles. **Nothing of it is proven on Windows until the owner tries it.**

| Asked for                                                                                             | State                                                                                                                                                  |
| ----------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| A new look by their own design rules, close to the app of Apple TV. They picked “Look 2” out of three | On every page, tested in the real window. See [REFERENCE.md](REFERENCE.md) and [DESIGN.md](DESIGN.md)                                                  |
| “Some things are not like well sized, not well placed”, so “look at every page”                       | Every page was looked at. Five windows from 960 to 2560 wide are tested                                                                                |
| A bar of the window in the style of Forgaya, “like in Discord”                                        | Its buttons are tested on the screens. Moving, snapping and the edges of the window are Windows’ own work, so **only a try on Windows can prove them** |
| Faults that the check of all pages found: a hidden message, cards without a name, an empty search     | Fixed, each with a test                                                                                                                                |

With a bar of its own, Windows does not show its snap choices when the mouse rests on maximize.
Win+Z still does, and so do the arrows with the Windows key.

### Version 0.9.0

What the owner asked for on 30 December 2026, after trying 0.8.0. “Real window” means the built app
on Linux, with made-up titles and a pretend Trackema.

| Asked for                                                                         | State                                                                                               |
| --------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------- |
| A glass look, first as pictures. They approved them: “This is very, very perfect” | Tested in the real window. See [DESIGN.md](DESIGN.md)                                               |
| A search bar only where it is needed                                              | On Home, Movies, Series and the search. Tested in the real window                                   |
| A hand cursor, and small animations everywhere                                    | Tested in the real window                                                                           |
| Movies was “very, very, very empty”                                               | One movie on top, larger posters, and a choice of what shows and in which order                     |
| One button that logs in through Trackema                                          | Tested in the real window. Trackema has it since 30 December                                        |
| The same notifications and switches as Trackema, and notifications of Windows     | Tested in the real window. Trackema has it since 30 December                                        |
| “Make sure that all the sizes, all the width, the height, everything is correct”  | Every page in five windows from 960 to 2560 wide, with very long names                              |
| After closing: “Keep running quietly”                                             | Staying open is tested in the real window. **The icon near the clock and its menu were never seen** |
| The updater “isn’t working”                                                       | It waits for the owner’s signing key. Settings now says that updates are not switched on yet        |

On 30 December the login, the list, both ways of the switch and “read” also worked by hand with the
real code of Trackema’s next release on a test computer, with a real browser and a real MongoDB.

The owner tried it on their Windows PC on 30 December, with the live Trackema: “All good”. They gave
no details, so what they did not name stays unproven there, above all the notifications of Windows.

Forgaya does not start with Windows, because nobody asked for that.

Changed since, for the next version: when Forgaya opens again from near the clock, it looks in the
folders and for an update, as at a start. The few things that Windows draws are dark.

The licenses of the libraries and the Inter font are in the app since step 4, on a page that About
leads to. The build collects them.

How updates work, and how the owner makes the key, is in [docs/ci.md](docs/ci.md#automatic-updates).
Tested on Linux in the real window: the question, “Later”, the progress, a changed file that is
refused, and a signed one that is installed. A real installer that was signed with a throwaway key
passes the check of the release. The workflows have never made a release.

## Phase 6

The calls, and how both sides become the same, are in [docs/trackit.md](docs/trackit.md).

| Piece                                                           | State                                                                                                                                                                                                                                |
| --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Signing in, signing up with the ten recovery codes, signing out | Tested, also in the real window on Linux                                                                                                                                                                                             |
| Watched marks and minutes, both ways                            | Tested against a pretend TrackIt, and **against the real new code of TrackIt on a test computer**, with a real MongoDB: marks from the buttons of the website, minutes between two computers, thousands of marks, and random stories |
| No internet, a slow TrackIt, its database away                  | Nobody is signed out, nothing waits, and both sides agree afterwards. Tested the same way                                                                                                                                            |
| The sign-in in Windows Credential Manager                       | Tried under Wine only. **Not proven on Windows**                                                                                                                                                                                     |
| The live TrackIt                                                | Used by the owner, and never contacted from here. It has the sync since 29 December. New recovery codes and taking out a wrong title wait for its next changes                                                                       |

### Decided by the owner

Ten choices, approved on 27 December 2026: “All ten are good”.

1. At the first sign-in both lists join: watched on either side is watched on both.
2. Something that was started shows in TrackIt under Currently watching, a movie too.
3. A series that was started in Forgaya has its alerts for new episodes on.
4. Marks from TrackIt arrive when Forgaya opens, and every 5 minutes while it is open.
5. A title that is removed in TrackIt keeps its marks in Forgaya, and goes back only when it is
   watched again.
6. Signing out keeps the progress on the computer and in TrackIt.
7. A second account on the same computer: Forgaya asks before it adds the progress to it.
8. Signing in is in Settings only. Since 0.9.0 it is one button that opens Trackema in the browser.
9. TrackIt’s sign-in of 30 days is renewed while Forgaya is used.
10. Signing up shows the recovery codes once, and reminds to confirm the email, because TrackIt
    deletes an account that is not confirmed after 7 days.

### Seven answers for version 0.7.0

The owner answered these on 29 December 2026.

| Question                                                  | Their answer                                                                                                                                 |
| --------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| Marking a whole series                                    | Forgaya asks first. It also asks before taking all marks away, and not for a series with one file                                            |
| A damaged AVI file                                        | VLC repairs it by itself, without its own question                                                                                           |
| A video that is marked as watched while it plays          | It stays watched                                                                                                                             |
| Marking an earlier episode by hand                        | Continue stays where the viewer was. A mark on a later episode still moves it forward                                                        |
| Correcting a wrong match                                  | What Forgaya put on the wrong title goes from TrackIt. What the viewer did in TrackIt stays                                                  |
| Closing while recovery codes are not saved, or lost codes | Forgaya asks first, and Settings can generate new codes. That needs the password, and the old codes stop working                             |
| Taking a title out of Continue watching                   | A button on its card. It is not marked as watched, keeps its minute, and comes back when it is played again. In TrackIt it stays where it is |

| Piece                                        | State                                                                                                             |
| -------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| All seven                                    | Tested, also in the real window on Linux, the AVI file with the real VLC. **Not proven on Windows**               |
| New recovery codes                           | Tested against a pretend TrackIt. The live one does not have the call yet, and Forgaya says so                    |
| Taking the wrong title itself out of TrackIt | The same. Until TrackIt can do it, the marks go and the empty title stays. See [docs/trackit.md](docs/trackit.md) |
| A title that 0.6.0 put in TrackIt            | It is not known who made its marks, so they all stay                                                              |

### A question for the owner

It stops nothing. When TrackIt says that a wrong title is watched, the file here is marked too.
After the match is corrected, that mark goes along to the right title. Should it, or should the file
be unwatched again?

### Tried by the owner

The owner tried version 0.7.0 on their Windows PC on 29 December 2026, with the live TrackIt: “All
steps work”. The steps were: installing it over the old version, correcting a wrong title, signing
in, a mark that goes to TrackIt, one that comes from there, and stopping a video and going on. They
gave no details. Still unproven on Windows: new recovery codes and the question about them, marking
a whole series, taking a title out of Continue watching, a damaged AVI, and marks that leave TrackIt
after a correction.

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

### Tried by the owner

The owner tried version 0.5.0 on their Windows PC on 27 December 2026: “All good, start TrackIt”.
They gave no details, so what is not named here stays unproven on Windows. They asked for one
change, in the series page, and agreed to how it works now: “make it similar to how Netflix works”,
in the same colors.

- The whole row of an episode plays it, or goes on where it was stopped. A small play button shows
  over the picture while the mouse is on the row.
- Nothing stays behind after a press. That was a fault in 0.5.0.
- The description of an episode is under its name, and the seasons are in one list that opens.
- The tick only marks.

### Speed

Measured on 27 December 2026 in the cloud, on Linux without a graphics card, with a built app. The
first column is about the size of the owner’s library.

| Work                               | 149 movies, 40 series, 1,500 episodes | 1,999 movies, 200 series, 20,000 episodes |
| ---------------------------------- | ------------------------------------- | ----------------------------------------- |
| The library, from Rust             | 6 ms                                  | 91 ms                                     |
| Home, after the page starts        | 0.26 to 0.34 seconds                  | 0.44 to 0.49 seconds                      |
| Opening Movies again               | 0.06 seconds                          | 0.20 seconds (first opening)              |
| Pressing Play until VLC is started | 13 ms                                 | 123 ms                                    |

Measured again on 30 December with the glass look and a library as large as the owner’s: a page is
built 0.06 seconds after the press, or 0.15 the first time. Drawing the blur and the shadows without
a graphics card takes 0.15 seconds more, and some seconds once after a start, on every page. A real
graphics card does that work, so only the owner’s PC can say how it feels.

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
| Look           | Deep water palette, “Glass at the side”, Mona Sans and Inter. Dark only in version 1. Soft amber `#D9BC8A` for warnings and soft red `#D98C97` for errors and deleting, only as small marks and outlines                          |
| Work           | Tests first. Feature branches by pull request into `develop`, then `main` for a release                                                                                                                                           |
| CI/CD          | Written early, switched off until version 1 is finished, runs on GitHub’s own machines because the repository is public                                                                                                           |
| Movie sets     | One poster that opens to show the movies of the set that are there. Inside it, Forgaya says which parts are missing. Parts that are not released yet do not count. A single movie of a set also shows as a set with missing parts |
| Zipped seasons | Shown with a note to unzip them. Forgaya never opens a zip                                                                                                                                                                        |
| Logo           | The F of film strip, resume bar and play button. See [DESIGN.md](DESIGN.md)                                                                                                                                                       |
| License        | AGPL-3.0, chosen on 29 December in place of “all rights reserved”. “Version 3 only” is our reading, not the owner’s word                                                                                                          |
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

- **Watching on the phone.** The owner asked for it on 31 December 2026 for later: “we’re not gonna
  do this now”. They want to watch the movies and series of the PC on their phone, and it “has to be
  totally free, very easy”. The plan that fits, not approved yet:
  - Forgaya itself is a small server on the home Wi-Fi. It is off until the viewer switches it on.
  - The phone opens it with a QR code from Settings, which also lets that phone in and no other.
  - The phone shows the library as a web page. Play opens the video in VLC on the phone, as it is,
    so nothing is converted.
  - To find out first: whether the minutes can come back from the phone, how VLC on Android opens
    from a page, subtitles in a file of their own, the question of the Windows firewall, and a PC
    that goes to sleep.
  - A second program such as Jellyfin beside Forgaya was looked at and turned down, because the
    viewer would have to set up and update two.
- **TrackIt’s own problems and its new design** are a task of their own. The owner wants to fix them
  and give it this design, and will send a list.
