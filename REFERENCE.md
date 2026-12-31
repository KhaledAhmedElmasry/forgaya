# Reference

What the owner of Forgaya said yes to, and nothing else. Read it before anything is drawn. How to
build it is in [DESIGN.md](DESIGN.md).

The look is **Glass at the side**, picked by the owner on 31 December 2026 out of three. It is close
to the app of Apple TV: the picture of a title fills a card, glass floats beside it, and what can be
pressed is softly raised. Forgaya and Trackema share it.

## 1. Colors

The palette is Deep water. No other color comes in, on any page or picture of the app.

| Name         | Hex       | For                                                                            |
| ------------ | --------- | ------------------------------------------------------------------------------ |
| `deep`       | `#0C1220` | Shadows, the shade under words on a picture, boxes to type in, words on `main` |
| `background` | `#131B2B` | Behind every page                                                              |
| `surface`    | `#1B2942` | Cards and rows, and where a picture is missing                                 |
| `raised`     | `#24364F` | The lighter corner of what is raised                                           |
| `line`       | `#2F4A63` | Thin lines, and the light on the edge of what is raised                        |
| `muted`      | `#5B91A3` | Marks and rings. Never words                                                   |
| `text`       | `#CFEAE0` | Words, light on glass, and the page that is open                               |
| `main`       | `#15D8B3` | The one main button, a switch that is on, and progress                         |
| `second`     | `#2F39A9` | Drawings                                                                       |
| `blue`       | `#2E6FA0` | Drawings                                                                       |
| `info`       | `#49A4BB` | Drawings, the knob of a switch that is off, and mixed into quiet words         |
| `warning`    | `#D9BC8A` | The small mark of a warning                                                    |
| `danger`     | `#D98C97` | The small mark of an error, and the line around a button that deletes          |

## 2. Letters and room

- Titles are in **Mona Sans**, wide and tight. Everything else is in **Inter**. There is no third
  one.
- Words are 16. Larger ones are 18, small ones 14, a number in a mark 13. Titles are 20, 26, 40, and
  up to 60 on a picture. There are no other sizes.
- 20 from the edge of the window, 24 between the menu and the page, 34 between two parts of a page,
  18 between a title and what is under it, 22 between posters.
- Corners are larger on larger things: 12, 15, 18, 26, 28, 30. A button has round ends.

## 3. The logo

- In the app it stands at the top of the menu, 24 from the edges of the menu. Under it there are at
  least 18 of free room, and nothing stands beside it.
- The drawing keeps its shape and colors. It is not turned, stretched, given a shadow or put on a
  bright picture.

## 4. Never

1. A color outside the palette, or a glow in `main` or `second`.
2. `main` on words, counts, icons or decoration.
3. All capitals, a small label over a title, or a strip of color on the edge of a card.
4. An icon in a box that only fills room, and a page of equal boxes.
5. Words on a picture that are hard to read: small ones need 4.5 to 1, large ones 3 to 1.

## 5. One done right: the page of a series

![The page of a series](docs/assets/app-series.png)

The wide picture fills a card with corners of 30, and the same picture lies behind the whole window,
very soft, so the glass of the menu has something to show. The picture gets darker to the left,
where the words are. They stand under each other from one left edge: the way back, the name in Mona
Sans, one quiet line of facts, two lines about the story, and the buttons. Only Play is in `main`.
“Mark as watched” is glass, and “Wrong title?” is plain words.

Under it one raised box holds the episodes. The one to go on with is larger and lighter than the
others. No strip or color marks it.

Five pictures to compare with are in `docs/assets`: `app-home.png`, `app-movies.png`,
`app-series.png`, `app-settings.png` and `app-notifications.png`.
