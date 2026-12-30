# Development

You need [Rust](https://rustup.rs), [Node.js 22](https://nodejs.org) or newer,
[pnpm](https://pnpm.io/installation), and Microsoft’s C++ Build Tools, as
[Tauri explains](https://v2.tauri.app/start/prerequisites/). Then:

```sh
pnpm install
pnpm app
```

## Branches

- `main` holds finished releases only.
- `develop` holds finished work that is waiting for a release.
- `feature/<name>` is where work happens. It goes into `develop` by pull request.

A commit says what it does in one line, such as `feat(vlc): open videos in VLC`. The words in front
are `feat`, `fix`, `test`, `docs`, `refactor`, `build` or `chore`.

## Tests come first

Write a test, watch it fail for the right reason, then write the code. A test must fail when the
behavior breaks, not when the wording of the code changes.

| Command                                                 | What it checks                                  |
| ------------------------------------------------------- | ----------------------------------------------- |
| `pnpm check`                                            | Style, common mistakes and types of the screens |
| `pnpm test`                                             | The screens and the palette                     |
| `cargo fmt --all --check`                               | Style of the Rust code                          |
| `cargo clippy --workspace --all-targets -- -D warnings` | Common mistakes in Rust                         |
| `cargo test --workspace`                                | The Rust parts                                  |

### Known security problems in libraries

```sh
cargo install cargo-audit --locked   # once
cargo audit
pnpm audit
```

### With the real VLC

This opens VLC windows. It needs VLC and [ffmpeg](https://ffmpeg.org), and on Linux a user other
than root, because VLC refuses root.

```sh
cargo test -p forgaya-vlc --test real_vlc -- --ignored
```

### With the real password store

On Windows, this writes a made-up key to Credential Manager, under the name “Forgaya test”, and
removes it again. It is a part of `cargo test --workspace` there. Other systems have no store in
Forgaya yet, so there it does nothing.

```sh
cargo test -p forgaya-vault
```

### With the real code of TrackIt

The tests play against small pretend TrackIts. `crates/trackit/tests/agreed/calls.json` holds what
the real one refuses and keeps, and the pretend ones are held to that table. These tests ask the
real code the same, and play whole stories with it and its own buttons.

It runs on this computer, with an empty database and made-up secrets. **Never start it with the real
`MONGODB_URI`**, because these tests make many accounts. In a copy of TrackIt, with
[Docker](https://docs.docker.com/get-started/):

```sh
docker run -d --name forgaya-trackit-db -p 127.0.0.1:27018:27017 mongo:8

export NODE_ENV=production MONGODB_URI=mongodb://127.0.0.1:27018/ MONGODB_DB_NAME=forgaya_test
export MASTER_ENCRYPTION_KEY=$(printf '0123456789abcdef%.0s' 1 2 3 4)
export SESSION_SECRET=made-up-session-secret-of-32-letters CRON_SECRET=made-up-cron-secret
export APP_URL=http://127.0.0.1:3100 BREVO_API_KEY=
npm ci --include=dev
npm run build
npx next start -H 127.0.0.1 -p 3100
```

Then, in Forgaya:

```sh
FORGAYA_REAL_TRACKIT=http://127.0.0.1:3100 cargo test -p forgaya-trackit --test real
```

- Without that name in the environment these tests do nothing. An address that is not on this
  computer is refused.
- To see what happens when the database goes away, add `-- --ignored`. That runs for a minute. Stop
  the database and start it again meanwhile, with `docker stop forgaya-trackit-db` and
  `docker start forgaya-trackit-db`.
- The first build can stop with a notice that Next.js has a known weakness. Run it once more.
- TrackIt takes no new accounts for an hour after 5 tries with a taken address, and each run makes
  one. Then start it with another `MONGODB_DB_NAME`.

### With the real app window

This builds the app, opens it and presses its buttons.

```sh
cargo install tauri-driver --locked
pnpm tauri build --debug --no-bundle
pnpm test:e2e
```

The tests of playing also need VLC and ffmpeg, and python3 on Linux. Without them they are skipped,
and say so. They play short videos to the end, so they take about 3 minutes.

Linux also needs `webkit2gtk-driver`, and without a screen
`xvfb-run -a -s "-screen 0 2600x1500x24" pnpm test:e2e`. The screen has to be that large, because
`sizes.e2e.ts` opens every page in windows from 960 to 2560 wide. Windows also needs the
[Edge driver](https://developer.microsoft.com/microsoft-edge/tools/webdriver/) that matches the
installed Edge. Pictures of each page are saved in `tests/e2e/pictures`.

The tests make their own folders and keep their data apart. These names in the environment do this,
and only a debug build looks for them:

| Name                     | What it does                                                                                                                                             |
| ------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `FORGAYA_TEST_DATA`      | The folder for the saved data. With it, the TMDB key and the sign-in to TrackIt are kept in memory only, so no test touches the real password store      |
| `FORGAYA_TEST_TMDB`      | The address of the server to ask in place of TMDB, such as `http://127.0.0.1:5000`. It counts only beside the first. Without it, TMDB can not be reached |
| `FORGAYA_TEST_TRACKIT`   | The address of the server to ask in place of TrackIt. It counts only beside the first. Without it, TrackIt can not be reached                            |
| `FORGAYA_TEST_UNIVERSES` | The story worlds to know, in the shape of `crates/core/src/universes.txt`. It counts only beside the first. Without it, there are none                   |
| `FORGAYA_TEST_BROWSER`   | The full path of a file that takes the address in place of the browser. It counts only beside the first. Without it, no browser opens                    |
| `FORGAYA_TEST_DESKTOP`   | The full path of a file that takes the notifications in place of the desktop. It counts only beside the first                                            |
| `FORGAYA_TEST_TRAY`      | Any value. Forgaya then stays open when its window closes, as on Windows, without an icon                                                                |
| `FORGAYA_TEST_VLC`       | The full path of a program to open in place of VLC. It counts only beside the first. Without it, VLC is not there                                        |

`FORGAYA_TEST_UPDATES`, `FORGAYA_TEST_UPDATE_KEY` and `FORGAYA_TEST_PROGRAM` do the same for
updates: where `latest.json` is, the public key to check with, and a file that stands in for the
installed program. Without them, no test looks for an update.

`tests/e2e/fakeTmdb.ts` is such a server, with made-up titles in the shape of TMDB’s answers, and
`tests/e2e/fakeTrackIt.ts` is one that keeps accounts in memory. No test asks the real TMDB or the
live TrackIt, and none needs a key. **Never put a real key in a test.** `pnpm app` is not a test: it
uses your real password store and the real TMDB.

The folder window belongs to the system and no test can press it, so its answer is given to the page
instead: try the real one by hand.

### How fast it is

This makes a made-up library in a new folder, with saved details, pictures without content and a
third of it watched. Then it asks for what the screens ask for, and prints the times:

```sh
cargo run --release -p forgaya-speed -- ../forgaya-speed                # 2,000 movies, 200 series, 20,000 episodes
cargo run --release -p forgaya-speed -- ../forgaya-speed-2 150 40 1500  # movies, series, episodes
```

It measures only Rust. To see the same library in the window, open a debug build with
`FORGAYA_TEST_DATA` set to the full path of the `data` folder in there.

## The installer

On Windows:

```powershell
pnpm install
pnpm tauri build
```

On Linux, with `nsis` and `g++-mingw-w64-x86-64-posix` installed:

```sh
rustup target add x86_64-pc-windows-gnu
pnpm tauri build --target x86_64-pc-windows-gnu --bundles nsis
```

Linux needs these to build the app at all: `libwebkit2gtk-4.1-dev`, `libxdo-dev`, `libssl-dev`,
`libayatana-appindicator3-dev`, `librsvg2-dev`.

## The VLC trial

```sh
cargo build --release -p forgaya-vlc-trial --target x86_64-pc-windows-gnu
```

The program asks for a video, opens it in VLC three times, and writes `forgaya-vlc-trial-result.txt`
beside itself. The name of the video is left out of the result.
