# Design

How to build what [REFERENCE.md](REFERENCE.md) allows. The look is **Glass at the side**. The owner
picked it on 31 December 2026 out of three pictures, in place of the first glass look of 30
December. Version 1 is dark only. Do not change the design, or add a color, without the owner’s
word.

| Home                              | Movies                                |
| --------------------------------- | ------------------------------------- |
| ![Home](docs/assets/app-home.png) | ![Movies](docs/assets/app-movies.png) |

## Colors, by their job

They are in `src/styles/tokens.css`, and nowhere else. The hex of each is in
[REFERENCE.md](REFERENCE.md#1-colors).

| Job                                             | Color                                                                                           |
| ----------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Behind the window                               | `surface`, `background` and `deep`, from the top to the bottom                                  |
| Words                                           | `text`                                                                                          |
| Words that matter less                          | `quiet`, a mix of `text` and `info`. Never `info` or `muted` alone                              |
| Words on a bright button or row                 | `deep`                                                                                          |
| The one main button, on, and how far a video is | `main`                                                                                          |
| A mark that waits                               | `muted`, `line`                                                                                 |
| Something is wrong                              | `danger` and `warning`, as a small mark. `danger` is also the line around a button that deletes |

The tests in `tests/palette` hold this. They fail when a color is written outside `tokens.css`, when
`main`, `warning` or `danger` is used in a file where it has no job, when words are too quiet to
read, and when a size of words is made up. The window opens in `background`, so it never flashes
white.

![The palette sheet, with the light theme that comes after version 1](docs/assets/palette.png)

## Letters

The sizes of titles are in `src/styles/letters.css`, the others in `tokens.css`. Both fonts are
under the SIL Open Font License.

| Class           | Font      | Size                      | For                                                    |
| --------------- | --------- | ------------------------- | ------------------------------------------------------ |
| `title-stage`   | Mona Sans | 36 to 60, with the window | The title on the large picture of Home, Movies, Series |
| `title-details` | Mona Sans | 34 to 52, with the window | The title on its own page                              |
| `title-page`    | Mona Sans | 40                        | A page without a picture                               |
| `title-box`     | Mona Sans | 26                        | A question, an empty page, the shelf under a picture   |
| `title-part`    | Mona Sans | 20                        | A part of a page                                       |
| `text-lg`       | Inter     | 18                        | The line under a large title, a name that stands out   |
| `text-base`     | Inter     | 16                        | Words, buttons, names                                  |
| `text-sm`       | Inter     | 14                        | What is small and quiet                                |
| `text-mark`     | Inter     | 13                        | A number in a mark                                     |

Names and buttons have a weight of 650, the menu 550. Numbers that change stand still
(`tabular-nums`).

## What things are made of

Every look is a mix of the palette, and is in `src/styles/material.css`. Trackema uses the same
values.

| Look      | Class    | Means                                                  | Where                                                                               |
| --------- | -------- | ------------------------------------------------------ | ----------------------------------------------------------------------------------- |
| Glass     | `glass`  | It floats over something                               | The menu, second buttons on a picture, questions, lists that open                   |
| Raised    | `raised` | It can be pressed, or holds something                  | Cards, buttons, the box around the episodes                                         |
| Sunk      | `sunk`   | It waits for the viewer to type or choose, or is empty | The search, boxes to type in, tabs, a switch that is off, a part with nothing in it |
| Chosen    | `chosen` | This one is open                                       | The page in the menu, the tab that shows                                            |
| Shines    | `shines` | The one button that a page is about                    | Play, Continue, Log in with Trackema                                                |
| A picture | `framed` | A picture lies here                                    | The large card, posters, pictures of episodes                                       |
| Shade     | `shade`  | Words stand here                                       | On a picture, darker to the left                                                    |

`glass` blurs what is behind it, which costs time. So nothing that is on a page many times may use
it: small round buttons on posters use `glass-dot`. The wide picture of the page also lies behind
the whole window, very soft, so the glass has something to show. It is drawn small and made larger.

## Sizes and room

| What                          | Size                                                                 |
| ----------------------------- | -------------------------------------------------------------------- |
| The bar of the window         | 36 high, its three buttons 46 wide                                   |
| Menu                          | 226 wide, 20 from the window, corners 28                             |
| Row of the menu               | 46 high, corners 15                                                  |
| Page                          | 24 after the menu, 40 from the top, 20 from the right                |
| Between two parts of a page   | 34. A title to what is under it: 18                                  |
| Large picture                 | Corners 30. 54% of the window high on Home, 46% on Movies and Series |
| Card, and the box of episodes | Corners 26                                                           |
| Row, poster                   | Corners 18                                                           |
| Row of an episode             | 88 high, 112 for the one to go on with                               |
| Picture in a row              | Corners 12                                                           |
| Box to type in                | 46 high, corners 15                                                  |
| Button                        | 46 high, 50 on a picture, 42 in Settings, round ends                 |

The smallest window is 960 by 600. `tests/e2e/sizes.e2e.ts` opens every page in five windows, from
that one to 2560 wide, with very long names. It fails when something sticks out, is cut off, lies
over something else or is pulled wide. A screen at 125 or 150% is the same to a page as a smaller
window.

## The parts

They are in `src/shared/ui`, but for the menu, which is `src/app/Sidebar.tsx`.

| Part                     | For                                                                                                                                      |
| ------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `TitleBar`               | The bar of the window. See [below](#the-bar-of-the-window)                                                                               |
| `Hero`                   | One title on a large picture at the top of a page. When several take turns, it has [arrows and dots](#moving-between-the-large-pictures) |
| `BigPicture`             | The wide picture that fills a card, or a drawing of a night over hills without one                                                       |
| `Page`, `Section`        | A page with its title, and its parts                                                                                                     |
| `Button`                 | `shines` for the one main button, raised or glass for the others, a line for deleting                                                    |
| `TextButton`, `BackLink` | What is less than a button, and the way to the page above                                                                                |
| `Choice`, `Tabs`         | One out of a list that opens, and one out of a few that show                                                                             |
| `Switch`, `TextBox`      | On or off, and a box to type in                                                                                                          |
| `Dialog`                 | A question over the page                                                                                                                 |
| `Notice`, `EmptyState`   | Something is wrong, and there is nothing yet. Never an icon in a box                                                                     |

## How it answers and moves

The owner asked for this on 30 December 2026. It is in `src/styles/feel.css`.

- A hand cursor on all that can be pressed, and a change of color under the mouse.
- What is pressed gives way a little. A card comes up under the mouse, with a light line around its
  picture.
- The next large picture comes in over the last one in 420 ms, and its words from the side in 320
  ms. The arrows and dots stand still.
- A page slides in from the right, or from the left for one that is higher in the sidebar and on the
  way back. It takes 240 ms, and nothing waits for it.
- Nothing moves when Windows is set to show no animations.

A poster is always two wide and three high. TMDB’s logo in About keeps its own colors and is never
changed. See [tmdb.md](docs/tmdb.md#tmdbs-rules).

## The bar of the window

The owner asked for it on 31 December 2026: “Make it the same style as Forgaya. Like in Discord”. It
takes the place of the bar that Windows draws.

- It is empty but for minimize, maximize and close at its right end. The page and its colors go on
  behind it.
- The window is dragged by it, and a double click makes the window as large as the screen.
- It also lies over a question, so the window can be moved and closed at any time.
- Close does what closing always did: Forgaya can go on near the clock.
- The keyboard does not stop at its buttons, as in other apps of Windows. Alt+F4 and Alt+Space are
  still there.

## The pages

| Page              | What is on it                                                                                                                                                                                                                                  |
| ----------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Home              | The title to go on with, large. Then Continue watching, a row of movies and a row of series                                                                                                                                                    |
| Movies, Series    | One title, large, with Play, and [the way to others](#moving-between-the-large-pictures). Under it posters in a grid: all, not watched, watched or sets, the newest first or by name or year                                                   |
| A movie, a series | The wide picture, the description, Play or Continue, “Mark as watched”. A series has [its seasons and episodes](#the-episodes-of-a-series) under it, and the other series of its story world. What is missing is dashed and can not be pressed |
| A set             | Its movies, and the parts that are missing                                                                                                                                                                                                     |
| Notifications     | New episodes, the same list as in Trackema, with a switch for each series                                                                                                                                                                      |
| Settings          | One block: the folders, the TMDB key, the Trackema account, notifications of Windows and About. See [below](#settings)                                                                                                                         |
| Search            | Movies, sets and series, while the viewer types in [the box in the menu](#the-search)                                                                                                                                                          |
| “Wrong title?”    | Picks another title of TMDB                                                                                                                                                                                                                    |

![The app with a video that plays](docs/assets/app-playing.png)

Two things were not on the approved pictures. They use the same colors and shapes, and wait for the
owner’s word:

- **The bar “Playing in VLC”**, under the page while a video plays. Problems with playing show there
  too.
- **The two questions** in the middle of the window: the next episode, and which copy to play.

## Moving between the large pictures

The owner asked for it on 31 December 2026, after a try: “Try to see how Netflix or TV or Apple TV
do it, and just do like them.” On the page of Apple TV the picture takes the whole width, and the
dots lie inside it, in the middle under the buttons. The arrows of its rows are slim and upright,
and stand in the free margin at the side. Netflix shows its pages only after a login, so it was not
looked at.

- The picture takes the whole width of the page. No other picture looks in beside it.
- An arrow stands in the margin inside the picture, on each side, half way down. It is 36 wide, 72
  high and 14 from the edge, with corners of 15. Words begin at 72, so none is under it.
- A dot for each title, at most eight, lies in one dark pill inside the picture, 18 from its lower
  edge and in the middle. A press on a dot goes there.
- Both are `stage-way`: dark glass that can be seen on a bright picture and on a dark one, and
  darker while the mouse is on the picture. They stay still while the picture and its words move.
- They go round: after the last comes the first.
- The keyboard reaches both arrows, and stops once at the dots, where its arrow keys move them.

## Settings

The owner asked for it on 31 December 2026: “Put them all in one block”. All of it is one raised
card, at most 1240 wide and in the middle of a wider window, with its title over its left edge.

- A thin line is between two parts. The name of a part is on the left, and its rows are beside it.
  In a window under 1024 the name is over them.
- A row says what it is and what it is set to, and has at most one button. All buttons are 192 wide
  and 42 high, and end on one line at the right.
- What takes something away, as “Remove key” and “Log out”, is quiet words beside the button.
- What is asked or typed takes the place of the rows of its part.

## The bar that scrolls

It is ours on every page and in every list, because the one of Windows is gray and has arrows. It is
12 wide with a thin round bar of `text`, brighter while the mouse is on the page, and wider under
the mouse. Its room is always there, so nothing moves when a page gets longer. Nothing may set
`scrollbar-color` or `scrollbar-width`, which would bring back the one of Windows.

## The search

The owner asked on 29 December 2026 for one that is always at hand. In this look it is in the menu,
under the logo.

- It is on Home, Movies, Series and the page of the search. The owner does not want it on the
  others: “Only where needed”. There its room closes, and the links under it glide up. While the
  library has no titles, it is not there either.
- The first letter opens the page of the search, and what is found changes with each letter.
- The cross, Escape, or taking the letters away leads back to the page that was open before.
- “Back to search” on a title brings the letters back. Any other page has an empty box.

## The episodes of a series

![A series, with the mouse on its second episode](docs/assets/app-series.png)

The owner tried a large Play button in each row and did not like it. On 27 December 2026 they
approved this in its place, “similar to how Netflix works”, with the colors left as they are:

- **The whole row plays.** Pressing it anywhere starts the episode, or goes on where the viewer
  stopped. Only the circle on the right does something else: it marks the episode.
- **A small round play button** shows on the picture while the mouse is on the row, and goes when
  the mouse leaves. With the keyboard it shows on the row that has the line around it. The episode
  to go on with always has it.
- **A thin line under the picture** shows how far the viewer got.
- **The episode to go on with** has a larger and lighter row.
- **In the row** are the picture, the number and the name, how long it is, and the description under
  the name, in two lines at most.
- **The seasons** are one drop-down list. It says how many episodes each has, and which seasons are
  watched. With one season there is only its name.

What follows from that, and was not said by the owner:

- While an episode plays, its row says “Playing in VLC” and has no play button.
- “Play from the beginning” is small text under the time of a started episode. It shows together
  with the play button.
- A row is always 88 high, so none moves when its description comes. Without a description, that
  room stays empty.
- The larger row moves the rows between its old and its new place. After a press on a circle it
  waits until the mouse leaves the list, so the circle stays under the mouse and a second press
  takes the mark back.
- The list of seasons opens under its button, or over it when there is more room. It stays inside
  the page, so the bar “Playing in VLC” never covers it.

Nothing that shows for the keyboard may stay behind after a press of the mouse. That was a fault in
version 0.5.0, and `src/app/useKeyboardMark.ts` and tests in `tests/e2e` hold it.

## Logo

<img src="src-tauri/icons/forgaya-icon.svg" width="96" alt="The Forgaya icon" />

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

## Decisions

The newest first. Every choice about the look goes here, with who made it.

| Date        | Choice                                                                                         | By                                                                    |
| ----------- | ---------------------------------------------------------------------------------------------- | --------------------------------------------------------------------- |
| 31 December | Arrows and dots for the large pictures, a bar that scrolls in our style, Settings in one block | Asked for by the owner after a try, and they said yes to the pictures |
| 31 December | The search only where it is needed, with no gap on other pages                                 | The owner                                                             |
| 31 December | A bar of the window in the style of Forgaya, as in Discord                                     | The owner                                                             |
| 31 December | “Look 2”, Glass at the side, for Forgaya and Trackema                                          | The owner                                                             |
| 31 December | Close to the app of Apple TV, with the glass and the soft raised look                          | The owner                                                             |
| 31 December | Mona Sans for titles, because their rules ask for more than Inter alone                        | Shown on the picture they picked                                      |
| 31 December | The search is in the menu, and the poster on the page of a title became the wide picture       | Shown on the picture they picked                                      |
| 30 December | The first glass look: “This is very, very perfect”                                             | The owner                                                             |
| 30 December | A hand cursor, and small animations everywhere                                                 | The owner                                                             |
| 30 December | No search in Settings                                                                          | The owner                                                             |
| 29 December | Softer colors for warnings and errors, as small marks only                                     | The owner                                                             |
| 27 December | Rows of episodes “similar to how Netflix works”, the logo, and the palette                     | The owner                                                             |
