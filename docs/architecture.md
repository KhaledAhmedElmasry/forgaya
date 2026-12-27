# Architecture

Forgaya is built in layers. An inner layer never knows about an outer one.

```mermaid
flowchart TD
    screens["Screens<br/>src (React)"] --> app["App<br/>src-tauri (Tauri)"]
    app --> actions["Actions<br/>crates/actions"]
    app --> vlc["VLC<br/>crates/vlc"]
    trial["VLC trial<br/>tools/vlc-trial"] --> actions
    trial --> vlc
    vlc --> actions
    actions --> core["Core rules<br/>crates/core"]
    vlc --> core
```

In phase 1 the app does not use `actions` or `vlc` yet. That happens in the Playing phase.

## The layers

| Layer       | Folder                                                                   | Holds                                                           | May use                                   |
| ----------- | ------------------------------------------------------------------------ | --------------------------------------------------------------- | ----------------------------------------- |
| Core rules  | `crates/core`                                                            | Positions, the 90% rule. Later: titles, reading file names      | Nothing else in the project               |
| Actions     | `crates/actions`                                                         | What the app can do, and the **ports** it needs                 | Core                                      |
| Connections | `crates/vlc`, later one crate each for folders, SQLite, TMDB and TrackIt | The real parts behind the ports                                 | Actions, core                             |
| App         | `src-tauri`                                                              | The window, and the choice of which part sits behind which port | Everything in Rust                        |
| Screens     | `src`                                                                    | What the viewer sees                                            | The app, only through `src/shared/bridge` |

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
- Only `src/shared/bridge` calls Rust.
- Every word comes from `src/shared/text/en.json`, so Arabic can be added as one more file.
- Every color comes from `src/styles/tokens.css`. See [design.md](design.md).

The window runs only the code and styles that come with the app. The rule for that is the CSP
in `src-tauri/tauri.conf.json`, and a test in `tests/e2e` slips in foreign code to prove it.
For this reason React’s `style={{…}}` is fine, but a `<style>` tag in a page is ignored.

What the screens may ask of Rust is listed in `src-tauri/capabilities/main.json`. Add only
what a screen needs.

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
| Tauri stays on version 2                                 | Version 3 is still an alpha                                                                                                                                                |
| Biome checks and formats the screens                     | One fast tool in place of two                                                                                                                                              |
| Installers made in the cloud use `x86_64-pc-windows-gnu` | It builds on Linux with open source tools. The Microsoft route needs Microsoft’s license terms accepted first. Release builds run on Windows with the normal `msvc` target |
