<div align="center">

<img src="src-tauri/icons/128x128.png" width="96" alt="The Forgaya logo" />

# Forgaya

**Your own movies and series, with posters, progress and resume.**

A fast Windows app for the videos already on your computer.

![Status: in development](https://img.shields.io/badge/status-in%20development-2F39A9)
![Platform: Windows 10 and 11](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-2E6FA0)
![Built with Rust, Tauri 2 and React](https://img.shields.io/badge/built%20with-Rust%20%C2%B7%20Tauri%202%20%C2%B7%20React-24364F)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-24364F)](LICENSE)

<img src="docs/assets/app-home.png" alt="The home page of Forgaya, with a movie to go on with and the titles that were started" />

</div>

> [!NOTE] Forgaya is **in development**. Its owner uses it on Windows, and the newest features were
> tested on Linux only. There is nothing to download until version 1.

## What it is

You choose the folder that holds your movies and the folder that holds your series. Forgaya finds
what is inside, gives every title its real name and poster, plays it in VLC, and remembers the
minute you stopped. An account is optional. With one, your progress stays in sync with
[Trackema](https://track-itt.vercel.app).

Forgaya only reads your files. It never renames, moves or deletes them.

## Features

Version 1 is built in seven phases. Only the ticked lines exist today.

- [x] The app window with its own bar, the menu and a search for your library
- [x] A small trial that checks VLC on your computer
- [x] Finds movies, movie sets, series, seasons, episodes and subtitles in your folders
- [x] Looks only for what changed since the last time
- [x] Real names and posters from TMDB, with your own free key
- [x] One poster for a movie set, which also says which part you do not have
- [x] The seasons and episodes of a series that you do not have
- [x] The other series of the same universe, for more than 80 story worlds
- [x] A “Needs your help” list, where you pick the right title when a name is unclear
- [x] Names and posters stay on your computer, so they show without the internet
- [x] Home, movies, series and search, with the names and pictures of episodes
- [x] Plays in VLC, goes on where you stopped, and marks a title watched at 90%
- [x] “Continue watching”, and the next episode when one ends
- [x] Asks which copy to play when you have two
- [x] Optional account, in sync with Trackema
- [x] New episodes of your series, in the app and as notifications of Windows
- [x] Stays as an icon near the clock when you close it
- [x] Looks for updates by itself, and asks before it installs one, from version 1 on

[PROGRESS.md](PROGRESS.md) says what is done, what is proven and what comes next.

## Names and posters

They come from [TMDB](https://www.themoviedb.org), a free movie database. It gives everyone a key of
their own:

1. Open [www.themoviedb.org/settings/api](https://www.themoviedb.org/settings/api) in the browser of
   a computer, and sign in or make a free account.
2. Ask for a key for your own use, and accept TMDB’s terms.
3. Copy the “API Key”.
4. In Forgaya, open **Settings**, paste it under **Names and posters**, and press **Save key**.

The key is kept in the password store of Windows and is sent to nobody but TMDB. Without a key,
Forgaya shows the names of your files.

## Playing

Install [VLC](https://www.videolan.org/vlc/) once. Forgaya opens every video in it, at the minute
where you stopped, and closes it when the video ends. The minute is saved every 5 seconds.

## Your account

It is optional, and without one everything stays on your computer. In **Settings**, press **Log in
with Trackema**. Your browser opens [Trackema](https://track-itt.vercel.app), and Forgaya never sees
your password. What you watch is then the same on both sides, with the minute where you stopped.
Forgaya sends the names and numbers of titles, never the paths of your files or your TMDB key.

When a new episode of one of your series is out, Trackema and Forgaya both tell you. Each series has
one switch for that, and it is the same in both.

## Pictures

The app today, with made-up titles:

| A series                                                                                                               | While VLC plays                                                                                                                               |
| ---------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| <img src="docs/assets/app-series.png" alt="The page of a series, with its seasons and episodes and what is watched" /> | <img src="docs/assets/app-playing.png" alt="The page of a series with a bar under it that says which episode plays in VLC and where it is" /> |

| Movies                                                                                 | A movie                                                                                                                   |
| -------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| <img src="docs/assets/app-movies.png" alt="The Movies page, with posters in a grid" /> | <img src="docs/assets/app-movie.png" alt="The page of a movie, with a wide picture, its description and a Play button" /> |

| When an episode ends                                                                                 | Search                                                                                                            |
| ---------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| <img src="docs/assets/app-next.png" alt="The next episode, with a Play button and a Close button" /> | <img src="docs/assets/app-search.png" alt="The search in the menu, and four titles that have the word lantern" /> |

| A set, with the part that is missing                                                                           | Needs your help                                                                          |
| -------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| <img src="docs/assets/app-set.png" alt="A movie set that is open, with a card for the part that is missing" /> | <img src="docs/assets/app-help.png" alt="The list of titles and files that need help" /> |

| The episodes that are missing                                                                                          | The same universe                                                                                                            |
| ---------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| <img src="docs/assets/app-missing.png" alt="The page of a series, with a dashed row for an episode that is missing" /> | <img src="docs/assets/app-universe.png" alt="Series of the same story world, two of them dashed because they are missing" /> |

| Choosing the folders                                                                                        | Settings                                                                                              |
| ----------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| <img src="docs/assets/app-folders.png" alt="Choosing which folder holds the movies and which the series" /> | <img src="docs/assets/app-settings.png" alt="The Settings page, with the folders and the TMDB key" /> |

| Your account                                                                                                | New episodes                                                                                                 |
| ----------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| <img src="docs/assets/app-account.png" alt="The Trackema account in Settings, signed in and just synced" /> | <img src="docs/assets/app-notifications.png" alt="The list of new episodes, and a switch for each series" /> |

## Built with

| Part        | Choice                                                                                                            |
| ----------- | ----------------------------------------------------------------------------------------------------------------- |
| The work    | [Rust](https://www.rust-lang.org)                                                                                 |
| The window  | [Tauri 2](https://v2.tauri.app)                                                                                   |
| The screens | [React](https://react.dev), [TypeScript](https://www.typescriptlang.org), [Tailwind CSS](https://tailwindcss.com) |
| The names   | [TMDB](https://www.themoviedb.org)                                                                                |
| Saved data  | [SQLite](https://www.sqlite.org)                                                                                  |
| The account | [Trackema](https://track-itt.vercel.app)                                                                          |
| The player  | [VLC](https://www.videolan.org)                                                                                   |

## How it is put together

The rules of the app sit in the middle and know nothing about VLC, TMDB or TrackIt. Each of those is
a separate part that can be replaced alone.

```text
crates/core       the rules: reading names, sorting a library, positions
crates/actions    what the app can do, and the ports it needs
crates/folders    lists the files on the disk
crates/store      the saved data, in SQLite, and the posters
crates/tmdb       the TMDB part
crates/trackit    the TrackIt part
crates/vault      keeps the TMDB key and the sign-in in the password store
crates/vlc        the VLC part
src-tauri         the Windows app, which joins everything
src               the screens
tools/vlc-trial   the VLC trial
tools/speed       measures the speed with a large made-up library
docs              architecture, TMDB, TrackIt, development, CI/CD
REFERENCE.md      what the design allows, and DESIGN.md how to build it
```

[docs/architecture.md](docs/architecture.md) explains the parts and the reasons.
[docs/tmdb.md](docs/tmdb.md) says how a title is matched, and which rules of TMDB are followed.
[docs/trackit.md](docs/trackit.md) says what is sent to TrackIt, and how both sides stay the same.
[docs/development.md](docs/development.md) has the commands to build and test it.

## Credit

<img src="src/shared/assets/tmdb-logo.png" width="120" alt="TMDB" />

This application uses TMDB and the TMDB APIs but is not endorsed, certified, or otherwise approved
by TMDB.

## License

**Copyright © 2026 Khaled Elmasry.** Forgaya has the
[GNU Affero General Public License, version 3 only](LICENSE) (AGPL-3.0-only).

You may use, change and share this code. If you share it, or run a changed copy as a service, keep
the copyright and give the people who use it your full code under this same license. It comes with
no warranty.

Libraries, the fonts Mona Sans and Inter, the TMDB logo and the names VLC, TMDB and Windows belong to their owners.
Forgaya is not connected to any of them.
