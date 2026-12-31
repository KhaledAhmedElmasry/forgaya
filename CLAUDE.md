# Forgaya

A Windows app for a person’s own movies and series: posters from TMDB, playing in VLC, resume,
and sync with TrackIt. Rust, Tauri 2, React, TypeScript, Tailwind.

**Read [PROGRESS.md](PROGRESS.md) first.** It says what is done, what comes next and what the
owner has decided. Then read the file in `docs/` for the part you are touching.

## Rules from the owner

1. **Do not assume.** The owner is the only source of truth. If PROGRESS.md does not answer a
   product question, ask one short question with options, and wait.
2. **One phase at a time.** The next phase starts on the owner’s word, after they have tried
   the last one on their PC.
3. **Tests come first.** Write a test, see it fail, then write the code. Tests check real
   behavior.
4. **Nothing “works on Windows” until the owner has tried it there.** Say what is proven and
   what is not.
5. **Never leave the palette.** Colors live in `src/styles/tokens.css` only. Before designing,
   generating or laying out anything, read [REFERENCE.md](REFERENCE.md) in full, and
   [DESIGN.md](DESIGN.md) for how to build it. Every color, size and spacing value comes from
   there. If something is not covered there, ask the owner and do not choose for yourself. When you
   are finished, check your own output against REFERENCE.md, fix what fails, and only then show it.
6. **Look up current documentation** with Context7 before using a library.
7. **Commits are in the owner’s name**, as author and committer:
   `Khaled Elmasry <69255060+KhaledAhmedElmasry@users.noreply.github.com>`. Add no extra lines
   to commit messages or pull requests.
8. **Branches:** work on `feature/<name>`, by pull request into `develop`. `main` gets
   finished releases only.
9. **CI/CD stays off** until version 1 is finished. It will run on GitHub’s own machines. See
   [docs/ci.md](docs/ci.md).
10. **The license is AGPL-3.0-only**, chosen by the owner. [LICENSE](LICENSE) holds its words,
    unchanged. A new library must be allowed to go with it.
11. **This repository is public.** Never commit a key, a password, a personal detail or a
    private address. The names of the owner’s own movies and files are private too, so tests
    and pictures use made-up titles. The history keeps everything, even after a delete.

## Commands

```sh
pnpm install          # once
pnpm app              # open the app while working on it
pnpm check            # style and types of the screens
pnpm format           # fix the style
pnpm test             # tests of the screens and the palette
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The slower tests, with the real VLC, the real password store, the real code of TrackIt and the real
window, are in [docs/development.md](docs/development.md). Run them when you touch one of those or
the screens.

## Where things go

| You are adding                               | Put it in                                                        |
| -------------------------------------------- | ---------------------------------------------------------------- |
| A rule about titles, positions or file names | `crates/core`                                                    |
| Something the app can do, or a port          | `crates/actions`                                                 |
| A real service or player behind a port       | its own crate in `crates/`                                       |
| A question to TMDB                           | `crates/tmdb`, by the rules in [docs/tmdb.md](docs/tmdb.md)      |
| A call to TrackIt                            | `crates/trackit`, by [docs/trackit.md](docs/trackit.md)          |
| A command the screens can call               | `src-tauri`: `commands.rs`, `build.rs`, `capabilities/main.json` |
| A page                                       | `src/pages/<name>`                                               |
| Something several pages know, as the library | `src/shared/library`                                             |
| A building block used by more than one page  | `src/shared/ui`                                                  |
| A word the viewer reads                      | `src/shared/text/en.json`                                        |
| A call to Rust                               | `src/shared/bridge`                                              |

`core` and `actions` never use Tauri, VLC, TMDB, SQLite or TrackIt.
[docs/architecture.md](docs/architecture.md) has the reasons.

## Before every pull request

1. Every command above passes.
2. PROGRESS.md is updated, and this file and `docs/` where they changed.
3. `git log --format='%an <%ae> | %cn <%ce>' develop..` shows only the owner.
4. `pnpm audit` and `cargo audit` find nothing.
5. The description follows the template and says what is not proven yet.
