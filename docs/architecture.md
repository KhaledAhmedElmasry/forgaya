# Architecture

Forgaya is built in layers. An inner layer never knows about an outer one.

```mermaid
flowchart TD
    screens["Screens<br/>src (React)"] --> app["App<br/>src-tauri (Tauri)"]
    app --> actions["Actions<br/>crates/actions"]
    app --> folders["Folders<br/>crates/folders"]
    app --> store["Saved data<br/>crates/store"]
    vlc["VLC<br/>crates/vlc"] --> actions
    trial["VLC trial<br/>tools/vlc-trial"] --> actions
    trial --> vlc
    folders --> actions
    store --> actions
    actions --> core["Core rules<br/>crates/core"]
```

The app does not use `vlc` yet. That happens in the Playing phase.

## The layers

| Layer       | Folder                                                                 | Holds                                                           | May use                                   |
| ----------- | ---------------------------------------------------------------------- | --------------------------------------------------------------- | ----------------------------------------- |
| Core rules  | `crates/core`                                                          | Positions, the 90% rule, reading file names, sorting a library  | Nothing else in the project               |
| Actions     | `crates/actions`                                                       | What the app can do, and the **ports** it needs                 | Core                                      |
| Connections | `crates/vlc`, `crates/folders`, `crates/store`, later TMDB and TrackIt | The real parts behind the ports                                 | Actions, core                             |
| App         | `src-tauri`                                                            | The window, and the choice of which part sits behind which port | Everything in Rust                        |
| Screens     | `src`                                                                  | What the viewer sees                                            | The app, only through `src/shared/bridge` |

A **port** is a Rust trait, such as `Player`. A **connection** is the real thing behind it,
such as `VlcPlayer`. To add another player, write one new crate that implements `Player`.
Nothing else changes.

Cargo enforces this: a crate can only use what its `Cargo.toml` lists. Never add a
connection to `core` or `actions`.

## The screens

```text
src/app       the frame: router, sidebar
src/pages     one folder per page
src/shared    ui (building blocks), text (every word), bridge (every call to Rust)
src/styles    tokens.css (the palette), base.css
```

- A page may use `shared`. A page never uses another page.
- The library is loaded once, in `src/shared/library`, and all pages share it.
- Only `src/shared/bridge` calls Rust.
- Every word comes from `src/shared/text/en.json`, so Arabic can be added as one more file.
- Every color comes from `src/styles/tokens.css`. See [design.md](design.md).

The window runs only the code and styles that come with the app. The rule for that is the CSP
in `src-tauri/tauri.conf.json`, and a test in `tests/e2e` slips in foreign code to prove it.
For this reason React’s `style={{…}}` is fine, but a `<style>` tag in a page is ignored.

What the screens may ask of Rust is listed in `src-tauri/capabilities/main.json`, and our own
commands in `src-tauri/build.rs` too. Add only what a screen needs. The shapes of the answers
are written twice, in `src-tauri/src/messages.rs` and in `src/shared/bridge/library.ts`.

## How Forgaya reads the folders

1. **List.** `crates/folders` lists every folder under the movies and the series folder, one
   level at a time and many folders at once. It never opens a file.
2. **Compare.** `check_library` compares path, size and time with what is saved, and writes only
   the differences. When nothing changed, nothing is written.
3. **Sort.** `sort_library` in `crates/core` turns the saved files into movies, sets, series and
   seasons. It looks at names only, so it is tested without a disk.

Opening the app does step 3 at once, so the library is there before the drive is asked. Steps 1
and 2 follow in the background.

Rules that keep the library safe:

- If the drive is not connected, or a folder is locked, its files stay in the library.
- Choosing other folders forgets the files of the old ones. Nothing on the disk is touched.
- The folders are always listed again, because exFAT drives do not keep the time of a folder
  right. The time and size of a **file** tell whether it changed.

Known limits:

- Links to folders are not followed, because one could lead back up and never end.
- A folder that holds several movies is taken for a set. TMDB will check this in phase 3.
- Discs copied as a folder (`VIDEO_TS`, `BDMV`) are listed as files that need help, and `.iso`
  files are ignored.
- A movie in two files, such as CD1 and CD2, is taken for two versions of it.
- Zips are never opened. One of 50 MB or more is taken for a zip of videos.

## How Forgaya follows VLC

1. It opens VLC with a web interface that answers only this computer, on a free port, with a
   new random password for every video.
2. It asks `/requests/status.json` for the time and the length.
3. When the VLC process ends, the last answer is where the viewer stopped.

What was learned from the real VLC 3.0.20, and is held by tests in `crates/vlc`:

- VLC says **zero** for a moment before it jumps to the start position. `resume.rs` hides
  that zero. Otherwise, closing a film right after opening it would lose the viewer’s place.
- VLC also says zero when a video is **stopped**, so a stop never moves the position.
- `--play-and-exit` closes VLC at the end of the video.
- `--qt-continue=0` stops VLC from asking its own “continue?” question.

Known limits:

- The password is one of the words VLC is started with, so other programs of the same
  Windows user can see it. It is worthless once that VLC closes.
- The Microsoft Store version of VLC has not been looked at.
- If the viewer opens **another** file in the same VLC window, its position would be taken
  for the first one. The Playing phase must compare `information.category.meta.filename`.

## Decisions

| Decision                                                 | Reason                                                                                                                                                                     |
| -------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The page is kept after `#` in the address                | An installed app has no web server to answer other addresses                                                                                                               |
| App identifier `io.github.khaledahmedelmasry.forgaya`    | It names the data folder on every computer, so it must never change. It uses the owner’s GitHub name because no domain is owned                                            |
| The screens ask Rust to open the folder window           | So the screens never get the right to open files or folders by themselves                                                                                                  |
| The saved data is in the _local_ data folder of Windows  | It is about the drives of this one computer, so it must not follow the user to another                                                                                     |
| Tauri stays on version 2                                 | Version 3 is still an alpha                                                                                                                                                |
| Biome checks and formats the screens                     | One fast tool in place of two                                                                                                                                              |
| Installers made in the cloud use `x86_64-pc-windows-gnu` | It builds on Linux with open source tools. The Microsoft route needs Microsoft’s license terms accepted first. Release builds run on Windows with the normal `msvc` target |
