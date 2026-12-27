# TrackIt

An account is optional. Without one, everything stays on the computer. With one, what the viewer
watched is the same in Forgaya and on [TrackIt](https://track-itt.vercel.app).

Forgaya talks only to TrackIt’s website. It never opens the database. It sends the number of a title
in TMDB, its name, its poster and year, what was watched and the minute. It never sends the path of
a file, or the TMDB key.

**State:** the first three calls below exist. `/api/sync` waits for a pull request in TrackIt that
the owner reviews and merges. Until it is live, Forgaya says that TrackIt is not ready for syncing
yet.

## Signing in

| Call                    | Sends                 | Gives                                                                    |
| ----------------------- | --------------------- | ------------------------------------------------------------------------ |
| `POST /api/auth/login`  | `{ email, password }` | The sign-in, as the cookie `wt_session`                                  |
| `POST /api/auth/signup` | `{ email, password }` | The same cookie, and `data.recoveryCodes`: ten codes that are shown once |
| `POST /api/auth/logout` | The cookie            | Ends that sign-in                                                        |

Problems come as `{ success: false, error: { code, message } }`. The codes that matter are
`UNAUTHORIZED`, `CONFLICT` (the address has an account), `RATE_LIMIT_EXCEEDED` and
`VALIDATION_ERROR`.

The password is sent once and never saved. The value of the cookie is kept in Windows Credential
Manager, beside the TMDB key, and never reaches the screens.

## `GET /api/sync`

Everything that Forgaya has to know about the account, in one answer:

```json
{
  "success": true,
  "data": {
    "user": { "email": "viewer@example.com", "isVerified": true },
    "items": [
      {
        "tmdbId": 101,
        "mediaType": "movie",
        "changedAt": 1798400000,
        "watched": false,
        "watchedEpisodes": [],
        "positions": [{ "seconds": 1660, "length": 7260, "at": 1798399990 }]
      },
      {
        "tmdbId": 202,
        "mediaType": "tv",
        "changedAt": 1798300000,
        "watched": false,
        "watchedEpisodes": [
          {
            "season": 1,
            "ranges": [[1, 5], [7, 7]]
          }
        ],
        "positions": [
          { "season": 1, "episode": 6, "seconds": 90, "length": 2700, "at": 1798299990 }
        ]
      }
    ]
  }
}
```

- All times are whole seconds since 1970. `changedAt` is the `updatedAt` of the title.
- `watched` is only for a movie. A series says it with its episodes.
- A title that was dropped or put on hold is in the list too.

## `POST /api/sync`

Sends what changed. Sending the same thing twice changes nothing the second time. At most 100
titles, and 2,000 videos in all.

```json
{
  "changes": [
    {
      "tmdbId": 202,
      "mediaType": "tv",
      "title": "Northern Lights",
      "posterPath": "/aurora.jpg",
      "yearRange": "2015 - 2019",
      "videos": [
        {
          "season": 1,
          "episode": 6,
          "at": 1798400100,
          "watched": true,
          "position": null
        },
        {
          "season": 1,
          "episode": 7,
          "at": 1798400200,
          "position": { "seconds": 61, "length": 2700 }
        }
      ]
    }
  ]
}
```

The answer is `data.items`, in the shape of `GET`, with the titles that were sent and are in the
account.

For each video:

- A movie has one video, without `season` and `episode`. Season 0 holds the specials.
- **`watched`** is `true` or `false`, and sets it to that. It is not a switch. Left out, it stays as
  it is.
- **`position`** is where the viewer stopped, or `null` for none. Left out, it stays. It is ignored
  if the account has a place with a later `at`.

For the title:

- **One that is not in the account yet** is added, if a video of it is watched or has a place.
  Otherwise it is left out, so nothing is added only to say that it was not watched. A series that
  is added this way has its alerts for new episodes on.
- **Its state** follows. A movie: watched, or else currently watching while it has a place, or else
  want to watch. A series: as TrackIt works it out today from the number of watched episodes, and
  also currently watching while an episode has a place.
- `updatedAt` changes only when something changed.

## Both calls

- **No sign-in, or one that ended:** 401 with `UNAUTHORIZED`.
- **The database can not be reached:** 503, and never 401. Otherwise a short problem would sign
  everyone out.
- A sign-in with less than 15 days left is renewed to 30 days.

## How both sides become the same

Forgaya remembers what the account said last. So it can tell what changed here and what changed
there:

| Changed here | Changed there | Then                                                                     |
| ------------ | ------------- | ------------------------------------------------------------------------ |
| Yes          | No            | It is sent                                                               |
| No           | Yes           | It is saved here                                                         |
| Yes          | Yes           | A watched mark is then the same on both. For the minute, the newest wins |

- **The first time** there is nothing to compare with. What is watched on one side becomes watched
  on both, and the newest minute wins.
- **A title that was removed in TrackIt** keeps its marks here, and is not sent. When the viewer
  watches it again, it goes back with all its marks.
- **A file with two episodes** counts as watched there for both. It becomes watched here when both
  are.
- **A title that TMDB does not know**, or that waits for the viewer’s help, stays on the computer
  until it is matched.
