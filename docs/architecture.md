# Architecture

Forgaya is built in layers. An inner layer never knows about an outer one.

```mermaid
flowchart TD
    screens["Screens<br/>src (React)"] --> app["App<br/>src-tauri (Tauri)"]
    app --> actions["Actions<br/>crates/actions"]
    app --> folders["Folders<br/>crates/folders"]
    app --> store["Saved data<br/>crates/store"]
    app --> tmdb["TMDB<br/>crates/tmdb"]
    app --> trackit["TrackIt<br/>crates/trackit"]
    app --> vault["Passwords<br/>crates/vault"]
    app --> vlc["VLC<br/>crates/vlc"]
    vlc --> actions
    trial["VLC trial<br/>tools/vlc-trial"] --> actions
    trial --> vlc
    folders --> actions
    store --> actions
    tmdb --> actions
    trackit --> actions
    vault --> actions
    actions --> core["Core rules<br/>crates/core"]
```

## The layers

| Layer       | Folder                                                                                          | Holds                                                                                                                                           | May use                                   |
| ----------- | ----------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------- |
| Core rules  | `crates/core`                                                                                   | Positions, the 90% rule, the next episode, reading file names, sorting a library, matching titles, movie sets, joining both sides of an account | Nothing else in the project               |
| Actions     | `crates/actions`                                                                                | What the app can do, and the **ports** it needs                                                                                                 | Core                                      |
| Connections | `crates/vlc`, `crates/folders`, `crates/store`, `crates/tmdb`, `crates/trackit`, `crates/vault` | The real parts behind the ports                                                                                                                 | Actions, core                             |
| App         | `src-tauri`                                                                                     | The window, and the choice of which part sits behind which port                                                                                 | Everything in Rust                        |
| Screens     | `src`                                                                                           | What the viewer sees                                                                                                                            | The app, only through `src/shared/bridge` |

A **port** is a Rust trait, such as `Player`. A **connection** is the real thing behind it, such as
`VlcPlayer`. To add another player, write one new crate that implements `Player`. Nothing else
changes.

| Port            | What it is for                                                         | Behind it                         |
| --------------- | ---------------------------------------------------------------------- | --------------------------------- |
| `Player`        | Opens a video and follows it                                           | `VlcPlayer` in `crates/vlc`       |
| `FolderReader`  | Lists the files on the disk                                            | `DiskFolders` in `crates/folders` |
| `LibraryStore`  | Saves the chosen folders and the files in them                         | `SqliteStore` in `crates/store`   |
| `TitleCatalog`  | Searches titles, and gives a title, its episodes, a set or a picture   | `Tmdb` in `crates/tmdb`           |
| `MatchStore`    | Saves which title is which, and what TMDB said about it                | `SqliteStore` in `crates/store`   |
| `PosterFolder`  | Keeps the pictures on the disk                                         | `PosterFiles` in `crates/store`   |
| `ProgressStore` | Saves what was watched, and where the viewer stopped                   | `SqliteStore` in `crates/store`   |
| `KeyVault`      | Keeps one password: the TMDB key, or the sign-in to TrackIt            | `SystemVault` in `crates/vault`   |
| `Account`       | Signs in and out, says what the account knows, and takes what is new   | `TrackIt` in `crates/trackit`     |
| `AccountStore`  | Saves who is signed in, and what the account said last                 | `SqliteStore` in `crates/store`   |
| `News`          | The list of new episodes in the account, and the switch of each series | `TrackIt` in `crates/trackit`     |
| `NewsStore`     | Saves that list, and whether new ones show on the desktop              | `SqliteStore` in `crates/store`   |

Cargo enforces the layers: a crate can only use what its `Cargo.toml` lists. Never add a connection
to `core` or `actions`.

## The screens

```text
src/app       the frame: router, sidebar, search bar
src/pages     one folder per page
src/shared    ui (building blocks), text (every word), bridge (every call to Rust)
src/styles    tokens.css (the palette), base.css
```

- A page may use `shared`. A page never uses another page.
- The library is loaded once, in `src/shared/library`, and all pages share it.
- What plays in VLC is in `src/shared/playing`. The library shows its place at once, before Rust has
  saved it. A page is redrawn once a minute for that, and only the bar follows each second.
- The library that Rust gives has no descriptions of episodes, because they would be most of it. The
  page of a series shows at once, and asks for its own with `episode_overviews`.
- `src/app/useKeyboardMark.ts` marks the page while the viewer uses the keyboard, and
  `src/styles/base.css` shows the focus only then. The window alone would also show it to who uses
  the mouse, when a dialog closes.
- `src/shared/visits` remembers how far each page was scrolled, for when the viewer comes back.
- Only `src/shared/bridge` calls Rust.
- Every word comes from `src/shared/text/en.json`, so Arabic can be added as one more file.
- Every color comes from `src/styles/tokens.css`. See [design.md](../DESIGN.md).

The window runs only the code and styles that come with the app. The rule for that is the CSP in
`src-tauri/tauri.conf.json`, and a test in `tests/e2e` slips in foreign code to prove it. For this
reason React’s `style={{…}}` is fine, but a `<style>` tag in a page is ignored.

What the screens may ask of Rust is listed in `src-tauri/capabilities/main.json`, and our own
commands in `src-tauri/build.rs` too. Add only what a screen needs. The shapes of the answers are
written twice, in `src-tauri/src/messages` and in `src/shared/bridge`.

## How Forgaya reads the folders

1. **List.** `crates/folders` lists every folder under the movies and the series folder, one level
   at a time and many folders at once. It never opens a file.
2. **Compare.** `check_library` compares path, size and time with what is saved, and writes only the
   differences. When nothing changed, nothing is written.
3. **Sort.** `sort_library` in `crates/core` turns the saved files into movies, sets, series and
   seasons. It looks at names only, so it is tested without a disk.

Opening the app does step 3 at once, so the library is there before the drive is asked. Steps 1 and
2 follow in the background.

Step 3 is most of the work of showing a saved library. So `saved_library` in `crates/actions` keeps
the last one, and sorts again only when the saved files are different. The first time is while the
window opens.

Rules that keep the library safe:

- If the drive is not connected, or a folder is locked, its files stay in the library.
- Choosing other folders forgets the files of the old ones. Nothing on the disk is touched.
- The folders are always listed again, because exFAT drives do not keep the time of a folder right.
  The time and size of a **file** tell whether it changed.

Known limits:

- Links to folders are not followed, because one could lead back up and never end.
- A folder that holds several movies is taken for a set until TMDB knows the movies. See
  [tmdb.md](tmdb.md#movie-sets).
- Discs copied as a folder (`VIDEO_TS`, `BDMV`) are listed as files that need help, and `.iso` files
  are ignored.
- A movie in two files, such as CD1 and CD2, is taken for two versions of it.
- Zips are never opened. One of 50 MB or more is taken for a zip of videos.

## How Forgaya finds names and posters

1. **Look.** After every scan, `match_library` in `crates/actions` picks the titles that still need
   a name, a poster or a set. Most of the time that is none, and TMDB is not asked at all.
2. **Decide.** It asks the catalog, and `decide` in `crates/core` says which answer is the title.
   When it is not sure, the viewer is asked.
3. **Save.** The answer goes into `forgaya.db`, and the pictures into the `posters` folder.
4. **Arrange.** `arrange_movies` in `crates/core` makes the cards: single movies, and sets with the
   parts that are missing. This happens each time the library is shown.

One run works at a time. A new one makes the one before it stop. While it works, the screens load
the library again every few seconds, so names and posters show as they come.

[tmdb.md](tmdb.md) has the rules for matching, and the rules of TMDB.

### How a picture reaches the window

The posters are files in the `posters` folder, beside `forgaya.db` in the data folder of the app.
Rust gives the screens the path of the file, and `posterAddress` in `src/shared/bridge` turns it
into an address of Tauri’s asset protocol.

- That protocol opens **the posters folder and nothing else**. Its scope in `tauri.conf.json` is
  empty, and `src-tauri/src/main.rs` adds this one folder when the app starts.
- The window loads no picture from the internet. The CSP allows only the app’s own pictures and that
  protocol.
- The name of a poster comes from TMDB and becomes the name of a file. `is_poster_name` lets only
  letters, digits, `-` and `_` through, before `.jpg` or `.png`.

### Where the key is

The TMDB key is in Windows Credential Manager, through `crates/vault`. It is not in the database or
in any other file of Forgaya.

The screens send the key to Rust once, when the viewer saves it. After that they can only ask
**whether** there is a key: no command gives it back. The window shows names from files and from
TMDB, so it is the part where foreign words arrive. If something there ever went wrong, there would
be no saved key to take. The key is also left out of every error, and code that prints it for a log
gets the word “hidden”.

Known limit: other programs of the same Windows user can read what is in Credential Manager.

## How a video plays

1. **Find.** The screens send the title, the episode and maybe a copy. `find_video` in
   `crates/actions` looks for that copy in the saved library. The path from the screens is only
   compared, and never opened, so nothing outside the library can be played.
2. **Make place.** `NowPlaying` lets one video play at a time. If one is open, its minute is saved
   and its VLC is closed. Only then does the new one open. If the new one can not be played at all,
   the open one is left alone.
3. **Follow.** `play_video` runs on a thread of its own until VLC closes. It looks at VLC twice a
   second and saves every 5 seconds and at the end. So a crash of Forgaya loses 5 seconds at most.
4. **Tell.** The screens get an event for each new second. The last one is `closed`, with the
   episode that follows, or `failed`.

A look that fails is passed over, because VLC can be busy and a computer can sleep. Only the end of
the VLC process ends the following.

### What is saved

The table `progress` in `forgaya.db` holds one line for each movie or episode: watched or not, the
minute, the copy that was played last, and when that changed. Its key is the **name** and not the
path. So it stays when a file moves, when it is gone for a while, and when other folders are chosen.
It is the only thing in the database that can not be made again.

A name gets its year from any file of the title, so it can change when a file comes or goes.
`join_same_titles` then gives what was saved under the old name to the title that is there now: by
the match in TMDB, or else by the name, if only one year goes with it. With a remake it does not
guess. What the viewer picked in “Needs your help” moves along in the same way, at the next match.

- From 90% on, a video is watched and has no minute, so it starts from zero the next time. It stays
  watched while it is watched again.
- Marking as watched by hand removes the minute. Taking the mark away keeps the minute, if there is
  one, and the copy.
- Each change reads and writes in one step, because a video can play while it is marked by hand.
- The time of a change is always after all others, also when the clock of the computer was set back.

### Which episode comes next

`next_episode` in `crates/core` decides what Continue plays:

1. The episode that was played last, if it is not finished.
2. Otherwise the first one after it that is not watched, also in a later season. Zipped seasons are
   passed over, and a file with several episodes counts as one.
3. If there is none after it, the first one that was skipped.
4. If all are watched, nothing.

Specials come only while the viewer is in them. After the last one, the seasons go on where they
were left. A series that is only specials plays them.

An episode that was watched counts also after its file was deleted, so Continue goes on after it.

An episode that was left in the middle comes back only if nothing in the series was played after it.

### Files that are the same title

Two files with different names can be the same title of TMDB. `join_same_titles` in `crates/core`
makes one movie of them with several copies, and one series of two folders. It does so only for a
match that is sure or picked, never for a name that is kept or a match that is unsure.

- What was watched is saved under the name of the file that played, and put together when it is
  shown: watched if one of them is, with the newest minute. So if the match was wrong and they part
  again, each has its own.
- The joined title goes by the name of a file that the rules matched, before one that the viewer
  picked. Correcting its match changes that file, and the others stay where they are.

### When the window is closed

On Windows, Forgaya stays open as an icon near the clock. The owner chose that on 30 December 2026:
“Keep running quietly”. Closing the window only hides it. The icon opens it again, and its menu has
**Open Forgaya** and **Close Forgaya**, which ends the program. It never starts with Windows by
itself. This is in `src-tauri/src/tray.rs`. While the window is hidden, the account is asked every
15 minutes and nothing else happens. When it shows again, Forgaya looks in the folders and for an
update, as at a start.

Other systems have no icon yet, so there closing the window ends Forgaya. While a video plays it
waits until VLC closes, there and after “Close Forgaya” too.

If Forgaya is opened again while it runs, the first one shows its window and the second one ends.
This is in `src-tauri/src/only_one.rs`:

- The first one holds a lock on `open.lock` in the data folder. The system takes that lock away when
  the process ends, even after a crash.
- It listens on a port of this computer only, and writes the port in `open.port`. The second one
  asks there. All it can ask for is to show the window.
- If the first one does not answer for 15 seconds, the second one opens all the same. Both can then
  write to the saved data without losing anything.

## How the account stays the same

An account is optional. [trackit.md](trackit.md) has the calls, and what is sent. The screens only
start things and hear how it goes: nothing waits for a sync.

1. **When.** `src-tauri/src/app_account` has one thread for it. It syncs when Forgaya opens, every 5
   minutes, every minute while a video plays, when VLC closes, 3 seconds after a mark or a match,
   and by hand. One sync runs at a time. One that is asked for meanwhile runs after it.
2. **Ask.** `sync` in `crates/actions` asks the account for everything it knows.
3. **Join.** It takes the titles that have a match that is sure or picked, by their numbers in TMDB.
   `join_title` in `crates/core` says for each what is new here and what is new there.
4. **Save.** What is new here and what the account said are saved in one step. If the viewer watched
   or marked one of these videos in between, nothing is saved and step 3 begins again.
5. **Send.** What is new for the account goes to it, and its answer is joined in the same way.

It can stop between any two of these, also when Forgaya is killed, and the next sync ends in the
same place.

### Whose change it is

The tables `account_titles` and `account_videos` hold what the account said last. What is different
from that here was changed here, and what is different there was changed there.

- **A missing mark is not an unwatched video.** It can also be missing because a match was corrected
  or because the TMDB key was removed. So `progress` holds when the viewer took a mark away, in
  `unmarked_at`, and only that is sent.
- **A mark is noted before it is sent.** If the answer is lost, the next sync still knows that it
  was sent, and what the viewer did after that counts.
- **What the viewer does here** gets a time after all others, as before. What the account brings
  keeps the time that it has there, but is never later than now.
- **The account says only when a title changed**, and not when each episode was watched. If a place
  was saved in the title within the 5 minutes before that, the marks count as older than the place.
  So Continue goes on in the right episode.
- **A title that was removed in TrackIt** is remembered as removed. Only something that is watched
  after that sends it back, with all its marks.
- **A title that was removed and added again** has a later `addedAt`. What the account said before
  is then gone, so the marks here are kept, and both sides are joined as for the first time.
- **A mark takes the minute away** in TrackIt. So when a video that is being watched again gets its
  mark, its minute goes along.

### When a match is corrected

What Forgaya remembers of a title also says what this computer put there: the title itself, a mark
or a minute. When the viewer picks another title, or keeps the name of the file, the store puts the
old number in the table `corrected`. The next sync takes back what came from here and is not backed
by another file, and asks for the title to be removed if nothing else is in it. The correction is
forgotten when the account has answered. A match that the rules change by themselves corrects
nothing.

### More than one account on one computer

What is remembered belongs to one account. When another one signs in, nothing is synced until the
viewer answers. Then the memory starts anew. If they do not add what was watched here,
`account.starts_at` holds the last change until then, and nothing up to there is sent.

After signing out, the memory stays. So when the same account signs in again, it goes on where it
was. Only a new account that is made here with the same address starts anew: TrackIt deletes one
that is not confirmed, and what the old one said is not about the new one.

### Where the sign-in is

The sign-in is in Windows Credential Manager, as “TrackIt sign-in”. Like the TMDB key, no command
gives it back to the screens. It is not in an error or in a log. Redirects are not followed, so it
only goes to TrackIt’s own address. The window does not remember what is typed in its boxes, because
`generalAutofillEnabled` is off.

The viewer signs in on the website, in their own browser, as RFC 8252 describes. So the password
never reaches Forgaya. `crates/trackit/src/browser.rs` waits for the answer on a port of this
computer only, for ten minutes at most, and takes only the one that belongs to its own question.
[trackit.md](trackit.md#signing-in-through-the-website) has the steps.

Only making new recovery codes asks for the password inside Forgaya. It is sent once and not kept.

Recovery codes come from TrackIt once, and stay in the memory of the screens until the viewer has
saved them. Rust only knows that there are some. While there are, closing the window sends
`askBeforeClosing` to the screens in place of closing. If no screen listens any more, it closes.

Only a 401 with the code `UNAUTHORIZED` ends a sign-in. A page that a hotel or a proxy puts in the
way does not.

### How it is tested

`crates/trackit/tests/pretend` is a small TrackIt that does what trackit.md says. A table of calls
that the real code of TrackIt was asked too holds it to that. The tests play stories between two
computers and the website with it, and random ones, until all are quiet. Then all have to agree, and
nothing that was watched may be lost. `crates/core/tests/account` does the same with thousands of
stories and the rules alone.

### When Forgaya closes

After the last video, or when a mark still waits, the window is hidden and Forgaya syncs once more,
for 10 seconds at most. What did not arrive goes the next time that it is open. If Forgaya is opened
again meanwhile, the new one waits until the old one has ended, and then opens its window.

Known limits:

- With a TrackIt that does not say `addedAt`, a title that is removed and added again between two
  syncs looks like one whose marks were all taken away. So they are taken away here too.
- If an account is deleted and made again on the website with the same address, Forgaya takes it for
  the old one with all titles removed. Then only what is watched after that goes to it.
- If two Forgayas are open at once, which is rare, and another account signs in in one of them, the
  other one can go on with the sign-in of the first account until it is closed.
- What version 0.6.0 put in the account counts as the viewer’s own, because it did not save who did
  it. So it stays when a match is corrected.
- When two computers had the same wrong match, one can leave the title in the account, with nothing
  in it.
- A mark that came from the account for a wrong title goes along to the right one.
- With “only what is watched from now on”, a video that was watched before and is played again is
  sent with its old mark.
- The minute of a file with two episodes goes to the first of them. A minute that the account has in
  the second one is left alone, and is not used for that file.
- What was watched of a file with two episodes counts for the first one only, if the file is deleted
  before it was synced.
- With a wrong clock on one of the computers, the wrong minute can win when both went on. Marks do
  not depend on clocks.
- Signing out without the internet leaves the sign-in open on TrackIt until it runs out. Nobody has
  it then.

## How Forgaya follows VLC

1. It opens VLC with a web interface that answers only this computer, on a free port, with a new
   random password for every video.
2. It asks `/requests/status.json` for the time and the length.
3. When the VLC process ends, the last answer is where the viewer stopped.

What was learned from the real VLC 3.0.20, and is held by tests in `crates/vlc`:

- VLC says **zero** for a moment before it jumps to the start position. `resume.rs` hides that zero.
  Otherwise, closing a film right after opening it would lose the viewer’s place.
- VLC also says zero when a video is **stopped**, so a stop never moves the position.
- `--play-and-exit` closes VLC at the end of the video. If the viewer once pressed the repeat
  button, or set VLC to stay on the last picture, VLC keeps that for all windows and would never
  close. So `--no-loop`, `--no-repeat`, `--input-repeat=0` and `--no-play-and-pause` are there too.
- `--qt-continue=0` stops VLC from asking its own “continue?” question.
- VLC gives a new number, `currentplid`, to everything that is opened in a window. `our_video.rs`
  uses it, together with `information.category.meta.filename`, to tell the video that Forgaya opened
  from another one that the viewer opened in the same window. The name alone is not enough, because
  two seasons can both have a file `E01.mkv`.
- Words that begin with a colon and come after the video, such as `:start-time`, are only about that
  video. With `--start-time`, another file in the same window would start there too.
- `--sub-file` takes one subtitle only. `:input-slave` takes many, as `file://` addresses with `#`
  between them. VLC shows the first one and offers the others. Forgaya puts an English one first.
- VLC also looks for subtitles by itself and then offers some twice, so that is switched off for a
  video when Forgaya gives them.
- A video that starts after its own end closes at once and says nothing. That happens when the
  minute comes from a longer copy, and then it is opened again from the beginning. “At once” is
  counted from the first answer of VLC, because a virus scanner can make its start slow.
- A damaged video without a length has `length: -1`. It plays, and nothing is saved.

Known limits:

- All of this was tried with VLC on Linux. On Windows only opening, resuming, reading the position
  and closing at the end are proven.
- The password is one of the words VLC is started with, so other programs of the same Windows user
  can see it. It is worthless once that VLC closes.
- The Microsoft Store version of VLC has not been looked at.
- If Forgaya itself crashes while VLC plays, that VLC goes on and nobody saves its minutes.
- VLC on Windows may not open a path of more than 260 letters. Not tried.
- `pnpm app` uses the same data folder as an installed Forgaya, so only one of them can be open.

## Decisions

| Decision                                                  | Reason                                                                                                                                                                     |
| --------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| The page is kept after `#` in the address                 | An installed app has no web server to answer other addresses                                                                                                               |
| App identifier `io.github.khaledahmedelmasry.forgaya`     | It names the data folder on every computer, so it must never change. It uses the owner’s GitHub name because no domain is owned                                            |
| The screens ask Rust to open the folder window            | So the screens never get the right to open files or folders by themselves                                                                                                  |
| The saved data is in the _local_ data folder of Windows   | It is about the drives of this one computer, so it must not follow the user to another                                                                                     |
| Everything from TMDB is saved on the computer             | The library shows at once and without the internet, and TMDB is asked as little as possible                                                                                |
| Forgaya keeps itself to one window with a lock and a port | The plugin of Tauri for it brings a library with a known weakness on Linux                                                                                                 |
| Matches are saved by name and year, not by path           | They stay when a file moves, and when its folder is chosen again                                                                                                           |
| TMDB is asked with the certificates of Windows itself     | Windows keeps them up to date                                                                                                                                              |
| The account sends and gets marks, and never whole lists   | So two computers can change the same title at once and both changes stay                                                                                                   |
| Updates come from Tauri’s updater, called from Rust       | The screens can only ask to look and to install, and never say from where. Signatures are checked with the version, so an old installer can not pass as a new one          |
| Tauri stays on version 2                                  | Version 3 is still an alpha                                                                                                                                                |
| Biome checks and formats the screens                      | One fast tool in place of two                                                                                                                                              |
| Installers made in the cloud use `x86_64-pc-windows-gnu`  | It builds on Linux with open source tools. The Microsoft route needs Microsoft’s license terms accepted first. Release builds run on Windows with the normal `msvc` target |
