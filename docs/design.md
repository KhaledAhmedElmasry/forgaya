# Design

The approved design is the **Deep water** palette, a floating sidebar and the Inter font.
Version 1 is dark only. Do not change the design, or add a color, without the owner’s word.

| Home                            | Series                              |
| ------------------------------- | ----------------------------------- |
| ![Home](assets/design-home.png) | ![Series](assets/design-series.png) |

## Palette

![The palette sheet](assets/palette.png)

These are in `src/styles/tokens.css`, and nowhere else:

| Name         | Color     | Use                                               |
| ------------ | --------- | ------------------------------------------------- |
| `deep`       | `#0C1220` | The sidebar                                       |
| `background` | `#131B2B` | Behind every page                                 |
| `surface`    | `#1B2942` | Cards and rows                                    |
| `raised`     | `#24364F` | Hover, inputs, second buttons                     |
| `line`       | `#2F4A63` | Borders                                           |
| `muted`      | `#5B91A3` | Quiet marks. Too dark for small text on `surface` |
| `text`       | `#CFEAE0` | Text                                              |
| `main`       | `#15D8B3` | Buttons, progress, the open page                  |
| `second`     | `#2F39A9` | Highlights                                        |
| `blue`       | `#2E6FA0` | Charts and pictures                               |
| `info`       | `#49A4BB` | Small text                                        |

On the sheet but **not approved yet**, so not in the code: warning `#FFC46B` and danger
`#FF7A85`. Ask before the first screen that needs one. The light theme on the sheet comes
after version 1.

Three tests in `tests/palette` hold this:

- A color written outside `tokens.css` fails.
- The finder of such colors is itself tested.
- The window opens in `background`, so it never flashes white.

## Shapes and sizes

| What          | Size                                                               |
| ------------- | ------------------------------------------------------------------ |
| Sidebar       | 202 wide, 16 from the left, 30 from the top and bottom, corners 18 |
| Sidebar row   | 42 high, corners 10                                                |
| Page          | 32 after the sidebar, 40 from the right, 30 from the top           |
| Card          | Corners 14                                                         |
| Button        | Corners 8                                                          |
| Page title    | 40, bold                                                           |
| Section title | 20, bold                                                           |

The play mark is a placeholder until the real logo is chosen.
