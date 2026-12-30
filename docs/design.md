# Design

The approved design is the **Deep water** palette with a **glass** look, a floating sidebar and the
Inter font. The owner approved the glass look on 30 December 2026 from pictures: “This is very, very
perfect”. Version 1 is dark only. Do not change the design, or add a color, without the owner’s
word.

| Home                         | Movies                           |
| ---------------------------- | -------------------------------- |
| ![Home](assets/app-home.png) | ![Movies](assets/app-movies.png) |

## Palette

![The palette sheet](assets/palette.png)

These are in `src/styles/tokens.css`, and nowhere else:

| Name         | Color     | Use                                                               |
| ------------ | --------- | ----------------------------------------------------------------- |
| `deep`       | `#0C1220` | The sidebar                                                       |
| `background` | `#131B2B` | Behind every page                                                 |
| `surface`    | `#1B2942` | Cards and rows                                                    |
| `raised`     | `#24364F` | Hover, inputs, second buttons                                     |
| `line`       | `#2F4A63` | Borders                                                           |
| `muted`      | `#5B91A3` | Quiet marks. Too dark for small text on `surface`                 |
| `text`       | `#CFEAE0` | Text                                                              |
| `main`       | `#15D8B3` | Buttons, progress, the open page                                  |
| `second`     | `#2F39A9` | Highlights                                                        |
| `blue`       | `#2E6FA0` | Charts and pictures                                               |
| `info`       | `#49A4BB` | Small text                                                        |
| `warning`    | `#D9BC8A` | The small mark of a warning                                       |
| `danger`     | `#D98C97` | The small mark of an error, the line around a button that deletes |

The owner chose the last two on 29 December 2026, because the first ones were too strong for this
palette. **They are never a filled area, and never the color of words.** `src/shared/ui/Notice.tsx`
draws the marks and `look="danger"` of `src/shared/ui/Button.tsx` the line, and nothing else uses
them.

The light theme on the sheet comes after version 1.

The tests in `tests/palette` hold this:

- A color written outside `tokens.css` fails.
- The finder of such colors is itself tested.
- The window opens in `background`, so it never flashes white.
- `warning` and `danger` are easy to see on every dark background, and are used in those two files
  alone.

## What things are made of

Every look is a mix of the palette, and is in `src/styles/material.css`. Trackema uses the same
values.

| Look   | Class    | Means                                               | Where                                                                        |
| ------ | -------- | --------------------------------------------------- | ---------------------------------------------------------------------------- |
| Glass  | `glass`  | It floats over something                            | The sidebar, the search bar, second buttons on a big picture, dialogs, lists |
| Raised | `raised` | It can be pressed, or holds something               | Cards, buttons, rows                                                         |
| Sunk   | `sunk`   | It is on, or waits for the viewer to type or choose | The open page in the sidebar, boxes to type in, a switch that is off         |
| Shines | `shines` | The one button that a page is about                 | Play, Continue, Log in with Trackema                                         |

Behind Home, Movies and the page of a title lies a big picture, from the top left corner of the
window, so the glass of the sidebar has something to show. Other pages have soft glows there.
`glass` blurs what is behind it, which costs time. So nothing that is on a page many times may use
it: small round buttons on posters use `glass-dot`.

## Shapes and sizes

| What          | Size                                                               |
| ------------- | ------------------------------------------------------------------ |
| Sidebar       | 216 wide, 16 from the left, 30 from the top and bottom, corners 22 |
| Sidebar row   | 44 high, corners 13                                                |
| Search bar    | Up to 380 wide, 48 high, round ends, in the top right corner       |
| Page          | 32 after the sidebar, 40 from the right, 30 from the top           |
| Card          | Corners 20                                                         |
| Row, picture  | Corners 18                                                         |
| Button        | 46 high, corners 14                                                |
| Poster        | 180 to 260 wide, larger in a larger window, corners 18             |
| Page title    | 42, bold                                                           |
| Section title | 20, bold                                                           |

The smallest window is 960 by 600. `tests/e2e/sizes.e2e.ts` opens every page in five windows, from
that one to 2560 wide, with very long names. It fails when something sticks out, is cut off, lies
over something else or is pulled wide. A screen at 125 or 150% is the same to a page as a smaller
window.

## How it answers and moves

The owner asked for this on 30 December 2026. It is in `src/styles/feel.css`.

- A hand cursor on all that can be pressed, and a change of color under the mouse.
- What is pressed gives way a little, and a card comes up under the mouse.
- A page slides in from the right, or from the left for one that is higher in the sidebar and on the
  way back. It takes 240 ms, and nothing waits for it.
- Nothing moves when Windows is set to show no animations.

A poster is always two wide and three high. TMDB’s logo in About keeps its own colors and is never
changed. See [tmdb.md](tmdb.md#tmdbs-rules).

## The pages

| Page              | What is on it                                                                                                                                                                                                                            |
| ----------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Home              | The title to go on with, large. Then Continue watching, a row of movies and a row of series                                                                                                                                              |
| Movies, Series    | One title, large, with Play. Under it posters in a grid: all, not watched, watched or sets, the newest first or by name or year                                                                                                          |
| A movie, a series | The poster, the description, Play or Continue, “Mark as watched”. A series has [its seasons and episodes](#the-episodes-of-a-series) under it, and the other series of its story world. What is missing is dashed and can not be pressed |
| A set             | Its movies, and the parts that are missing                                                                                                                                                                                               |
| Notifications     | New episodes, the same list as in Trackema, with a switch for each series                                                                                                                                                                |
| Settings          | The folders, the TMDB key, the Trackema account, notifications of Windows, updates and About                                                                                                                                             |
| Search            | Movies, sets and series, while the viewer types in [the bar at the top](#the-search-bar)                                                                                                                                                 |
| “Wrong title?”    | Picks another title of TMDB                                                                                                                                                                                                              |

![The app with a video that plays](assets/app-playing.png)

Two things were not on the approved pictures. They use the same colors and shapes, and wait for the
owner’s word:

- **The bar “Playing in VLC”**, under the page while a video plays. Problems with playing show there
  too.
- **The two questions** in the middle of the window: the next episode, and which copy to play.

## The search bar

The owner asked for it on 29 December 2026: at the top, as in the new design of TrackIt. It took the
place of “Search” in the sidebar.

- It is on Home, Movies, Series and the page of the search. The owner did not want it on the others,
  such as Settings. While the library has no titles, it is not there.
- It stays in its corner when the page scrolls.
- The first letter opens the page of the search, and what is found changes with each letter.
- The cross, Escape, or taking the letters away leads back to the page that was open before.
- “Back to search” on a title brings the letters back. Any other page has an empty bar.

### The episodes of a series

![A series, with the mouse on its second episode](assets/app-series.png)

The owner tried a large Play button in each row and did not like it. On 27 December 2026 they
approved this in its place, “similar to how Netflix works”, with the colors left as they are:

- **The whole row plays.** Pressing it anywhere starts the episode, or goes on where the viewer
  stopped. Only the circle on the right does something else: it marks the episode.
- **A small round play button** shows on the picture while the mouse is on the row, and goes when
  the mouse leaves. With the keyboard it shows on the row that has the line around it.
- **A thin line under the picture** shows how far the viewer got.
- **The current episode** has a lighter row, with a green mark at its left edge.
- **In the row** are the number, the picture, the name, how long it is, and the description under
  the name, in two lines at most.
- **The seasons** are one drop-down list. It says how many episodes each has, and which seasons are
  watched. With one season there is only its name.

What follows from that, and was not said by the owner:

- While an episode plays, its row says “Playing in VLC” and has no play button.
- “Play from the beginning” is small text under the time of a started episode. It shows together
  with the play button.
- A row is always 96 high, so none moves when its description comes. Without a description, that
  room stays empty.
- The list of seasons opens under its button, or over it when there is more room. It stays inside
  the page, so the bar “Playing in VLC” never covers it.

Nothing that shows for the keyboard may stay behind after a press of the mouse. That was a fault in
version 0.5.0, and `src/app/useKeyboardMark.ts` and tests in `tests/e2e` hold it.

## Logo

<img src="../src-tauri/icons/forgaya-icon.svg" width="96" alt="The Forgaya icon" />

An **F** made of a film strip with three holes. Its top bar is a resume bar, and a play button sits
below it. The owner chose it on 27 December 2026. Keep its shape and colors as they are.

| File                               | Use                                                                               |
| ---------------------------------- | --------------------------------------------------------------------------------- |
| `src-tauri/icons/forgaya-icon.svg` | The tile. Every app icon is made from it                                          |
| `src-tauri/icons/forgaya-mark.svg` | The mark alone, for dark backgrounds                                              |
| `src/shared/ui/LogoMark.tsx`       | The same mark inside the app, in the colors of the palette                        |
| `docs/assets/social-preview.png`   | The picture that shows when the repository is shared. It is set by hand on GitHub |

After a change, make the app icons again with `pnpm tauri icon src-tauri/icons/forgaya-icon.svg`,
and keep only the files that `src-tauri/tauri.conf.json` names.

The three holes blur into a gray stripe at 16 pixels. From 24 pixels up they are clear.
