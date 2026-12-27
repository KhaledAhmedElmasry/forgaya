<div align="center">

<img src="src-tauri/icons/128x128.png" width="72" alt="" />

# Forgaya

**Your own movies and series, with posters, progress and resume.**

A fast Windows app for the videos already on your computer.

![Status: in development](https://img.shields.io/badge/status-in%20development-2F39A9)
![Platform: Windows 10 and 11](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-2E6FA0)
![Built with Rust, Tauri 2 and React](https://img.shields.io/badge/built%20with-Rust%20%C2%B7%20Tauri%202%20%C2%B7%20React-24364F)

<img src="docs/assets/design-home.png" alt="The design of the Forgaya home page: a sidebar, a large banner, and rows of titles" />

<sub>This is the approved design with made-up titles. The app does not look like this yet.</sub>

</div>

## What it is

You choose the folder that holds your movies and the folder that holds your series. Forgaya
finds what is inside, gives every title its real name and poster, plays it in VLC, and
remembers the minute you stopped. An account is optional. With one, your progress stays in
sync with [TrackIt](https://track-itt.vercel.app).

Forgaya only reads your files. It never renames, moves or deletes them.

## Features

Version 1 is built in seven phases. Only the ticked lines exist today.

- [x] The app window, the sidebar and the five pages, still empty
- [x] A small trial that checks VLC on your computer
- [ ] Finds movies, series, seasons, episodes and subtitles in your folders
- [ ] Real names and posters from TMDB, with your own free key
- [ ] A “Needs your help” list for file names that are unclear
- [ ] Home, movies, series, search and settings with your library in them
- [ ] Plays in VLC, resumes where you stopped, and marks a title watched at 90%
- [ ] Optional account, in sync with TrackIt

<details>
<summary>What the app looks like today</summary>

<img src="docs/assets/app-home.png" alt="The Forgaya window today, with an empty library" />

</details>

[PROGRESS.md](PROGRESS.md) says what is done, what is proven and what comes next.

## Built with

| Part        | Choice                                                                                                            |
| ----------- | ----------------------------------------------------------------------------------------------------------------- |
| The work    | [Rust](https://www.rust-lang.org)                                                                                 |
| The window  | [Tauri 2](https://v2.tauri.app)                                                                                   |
| The screens | [React](https://react.dev), [TypeScript](https://www.typescriptlang.org), [Tailwind CSS](https://tailwindcss.com) |
| Saved data  | [SQLite](https://www.sqlite.org), from phase 3                                                                    |
| The player  | [VLC](https://www.videolan.org)                                                                                   |

## Run it

You need [Rust](https://rustup.rs), [Node.js 22](https://nodejs.org) or newer,
[pnpm](https://pnpm.io/installation), and Microsoft’s C++ Build Tools, as
[Tauri explains](https://v2.tauri.app/start/prerequisites/).

```powershell
pnpm install
pnpm app
```

To make the installer:

```powershell
pnpm tauri build
```

It appears in `target\release\bundle\nsis`. Everything else, including the tests, is in
[docs/development.md](docs/development.md).

## How it is put together

The rules of the app sit in the middle and know nothing about VLC, TMDB or TrackIt. Each of
those is a separate part that can be replaced alone.

```text
crates/core       the rules: positions, the 90% rule
crates/actions    what the app can do, and the ports it needs
crates/vlc        the VLC part
src-tauri         the Windows app, which joins everything
src               the screens
tools/vlc-trial   the VLC trial
docs              architecture, design, development, CI/CD
```

[docs/architecture.md](docs/architecture.md) explains the parts and the reasons.

## Copyright

Copyright © 2026 Khaled Elmasry. All rights reserved.

No license is given. You may not use, copy, change or share this code without written
permission.
