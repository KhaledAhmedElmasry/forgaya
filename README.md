<div align="center">

<img src="src-tauri/icons/128x128.png" width="96" alt="The Forgaya logo" />

# Forgaya

**Your own movies and series, with posters, progress and resume.**

A fast Windows app for the videos already on your computer.

![Status: in development](https://img.shields.io/badge/status-in%20development-2F39A9)
![Platform: Windows 10 and 11](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-2E6FA0)
![Built with Rust, Tauri 2 and React](https://img.shields.io/badge/built%20with-Rust%20%C2%B7%20Tauri%202%20%C2%B7%20React-24364F)
![All rights reserved](https://img.shields.io/badge/code-all%20rights%20reserved-24364F)

<img src="docs/assets/app-home.png" alt="The Forgaya window, with a sidebar and a library that is ready" />

</div>

> [!NOTE]
> Forgaya is **in development**. It finds a library, but has no posters and plays nothing yet.
> There is nothing to download until version 1.

## What it is

You choose the folder that holds your movies and the folder that holds your series. Forgaya
finds what is inside, gives every title its real name and poster, plays it in VLC, and
remembers the minute you stopped. An account is optional. With one, your progress stays in
sync with [TrackIt](https://track-itt.vercel.app).

Forgaya only reads your files. It never renames, moves or deletes them.

## Features

Version 1 is built in seven phases. Only the ticked lines exist today.

- [x] The app window, the sidebar and the five pages
- [x] A small trial that checks VLC on your computer
- [x] Finds movies, movie sets, series, seasons, episodes and subtitles in your folders
- [x] Looks only for what changed since the last time
- [ ] Real names and posters from TMDB, with your own free key
- [ ] A “Needs your help” list for file names that are unclear
- [ ] The finished home, movies, series and search pages
- [ ] Says which part of a movie set you do not have
- [ ] Plays in VLC, resumes where you stopped, and marks a title watched at 90%
- [ ] Optional account, in sync with TrackIt
- [ ] Updates itself, after asking

[PROGRESS.md](PROGRESS.md) says what is done, what is proven and what comes next.

## Pictures

The app today, with made-up titles. The posters come next:

| Choosing the folders                                                                                        | Movies                                                                                                 |
| ----------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| <img src="docs/assets/app-folders.png" alt="Choosing which folder holds the movies and which the series" /> | <img src="docs/assets/app-movies.png" alt="The Movies page, with a set of three movies as one card" /> |

| Series                                                                                              | Settings                                                                                                        |
| --------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------- |
| <img src="docs/assets/app-series.png" alt="The Series page, with the seasons of two series open" /> | <img src="docs/assets/app-settings.png" alt="The Settings page, with the folders and a file that needs help" /> |

Where it is going. This is the approved design, with made-up titles:

| Home                                                                                             | A series                                                                                         |
| ------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------ |
| <img src="docs/assets/design-home.png" alt="The design of the home page, with rows of titles" /> | <img src="docs/assets/design-series.png" alt="The design of a series page, with its episodes" /> |

## Built with

| Part        | Choice                                                                                                            |
| ----------- | ----------------------------------------------------------------------------------------------------------------- |
| The work    | [Rust](https://www.rust-lang.org)                                                                                 |
| The window  | [Tauri 2](https://v2.tauri.app)                                                                                   |
| The screens | [React](https://react.dev), [TypeScript](https://www.typescriptlang.org), [Tailwind CSS](https://tailwindcss.com) |
| Saved data  | [SQLite](https://www.sqlite.org)                                                                                  |
| The player  | [VLC](https://www.videolan.org)                                                                                   |

## How it is put together

The rules of the app sit in the middle and know nothing about VLC, TMDB or TrackIt. Each of
those is a separate part that can be replaced alone.

```text
crates/core       the rules: reading names, sorting a library, positions
crates/actions    what the app can do, and the ports it needs
crates/folders    lists the files on the disk
crates/store      the saved data, in SQLite
crates/vlc        the VLC part
src-tauri         the Windows app, which joins everything
src               the screens
tools/vlc-trial   the VLC trial
tools/speed       measures the speed with a large made-up library
docs              architecture, design, development, CI/CD
```

[docs/architecture.md](docs/architecture.md) explains the parts and the reasons.
[docs/development.md](docs/development.md) has the commands to build and test it.

## Copyright

**Copyright © 2026 Khaled Elmasry. All rights reserved.**

This code is public so that it can be seen, not so that it can be used. It is not open source.
Without written permission, you may not use, run, copy, change, share or build on any part of
it. The full words are in [LICENSE](LICENSE).

Libraries, the Inter font and the names VLC, TMDB and Windows belong to their owners. Forgaya is
not connected to any of them.
