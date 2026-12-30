# TrackIt

TrackIt is called **Trackema** since 29 December 2026, and that is its name on the screens. Its
address and its names in this code stay as they were.

An account is optional. Without one, everything stays on the computer. With one, what the viewer
watched is the same in Forgaya and on [TrackIt](https://track-itt.vercel.app).

Forgaya talks only to TrackIt’s website. It never opens the database. It sends the number of a title
in TMDB, its name, its poster and year, what was watched and the minute. It never sends the path of
a file, or the TMDB key.

**State:** syncing is live, and the owner uses it. Signing in through the browser and the
notifications wait for a pull request in TrackIt that the owner reviews and merges. Until then
Forgaya says that TrackIt can not do it yet.

## Signing in through the website

This is the only way in from the screens of Forgaya. The email and the password are typed on the
website, never here, and a new account is made there too.

It follows RFC 8252 (sign-in for desktop apps): the viewer's own browser, an answer to `127.0.0.1`,
and PKCE. The password never reaches Forgaya, and no address ever holds the lasting sign-in.

1. Forgaya makes three random values: `verifier` (43 to 128 characters of `A-Z a-z 0-9 - . _ ~`),
   `state` (16 to 200 characters of `A-Z a-z 0-9 - _`), and `challenge` = base64url without `=` of
   the SHA-256 of `verifier`.
2. It listens on `127.0.0.1` only, on any free port from 1024, for one answer at `/signed-in`.
3. It opens this in the default browser, with every value encoded:

   ```
   https://track-itt.vercel.app/connect?response_type=code&client_id=forgaya
     &redirect_uri=http://127.0.0.1:PORT/signed-in&state=STATE
     &code_challenge=CHALLENGE&code_challenge_method=S256
   ```

4. The website asks the viewer to sign in if they are not, and says that it is for Forgaya. After
   that it goes on by itself. If they are signed in already, it shows the account and one button,
   _Continue_.
5. The browser then opens one of these on Forgaya's port:

   | Address                                      | Means                        |
   | -------------------------------------------- | ---------------------------- |
   | `/signed-in?code=CODE&state=STATE`           | Go on with step 6            |
   | `/signed-in?error=access_denied&state=STATE` | The viewer pressed _Not now_ |

   Refuse any answer whose `state` is not the one from step 1, and keep waiting. Answer the browser
   with a 303 to `https://track-itt.vercel.app/connect/done`, or to `/connect/done?problem=1` when
   it did not work. That page tells the viewer to go back to Forgaya. Then stop listening. Also stop
   after about ten minutes, or when the viewer cancels.

6. `POST /api/auth/app/session` with `{ "code", "codeVerifier", "redirectUri" }`. `redirectUri` is
   the same as in step 3. The answer is the one of `POST /api/auth/login`: the cookie `wt_session`,
   and `data.user` with `id`, `email` and `isVerified`.

| Answer                    | Means                                                                     |
| ------------------------- | ------------------------------------------------------------------------- |
| 403 `FORBIDDEN`           | The code is older than two minutes, was used, or is not from this request |
| 400 `VALIDATION_ERROR`    | Something is missing or has a wrong shape                                 |
| 503 `SERVICE_UNAVAILABLE` | The database can not be reached. Ask the viewer to start again            |
| 404, without our JSON     | The website does not have this yet                                        |

A code works once. The sign-in that Forgaya gets is its own: signing out in the browser does not end
it, and signing out in Forgaya does not end the one in the browser.

`POST /api/auth/logout` with the cookie ends that sign-in. Signing in with an email and a password,
`POST /api/auth/login`, is only for Forgaya 0.8 and older.

Problems come as `{ success: false, error: { code, message } }`. The value of the cookie is kept in
Windows Credential Manager, beside the TMDB key, and never reaches the screens.

## New recovery codes

**State:** live since 29 December 2026.

`POST /api/auth/recovery-codes` with the sign-in cookie and `{ "password": "..." }` makes ten new
codes and ends the old ones at once. The codes come only in this answer:

```json
{ "success": true, "data": { "recoveryCodes": ["XXXX-XXXX-XXXX", "..."] } }
```

| Answer                    | Means                                                                      |
| ------------------------- | -------------------------------------------------------------------------- |
| 403 `WRONG_PASSWORD`      | The password is wrong. The sign-in is still good, and the old codes work   |
| 429 `RATE_LIMIT_EXCEEDED` | Five wrong passwords. It opens again 15 minutes after the first one        |
| 401 `UNAUTHORIZED`        | The sign-in ended                                                          |
| 400 `VALIDATION_ERROR`    | The password is missing                                                    |
| 503 `SERVICE_UNAVAILABLE` | The database can not be reached. Nothing says for sure that it did nothing |

When no answer arrives, the old codes may have ended already. Say so, and let the viewer make new
ones again. The sign-in is not renewed by this call.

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
        "addedAt": 1798000000,
        "changedAt": 1798400000,
        "watched": false,
        "watchedEpisodes": [],
        "positions": [{ "seconds": 1660, "length": 7260, "at": 1798399990 }]
      },
      {
        "tmdbId": 202,
        "mediaType": "tv",
        "addedAt": 1797000000,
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

- All times are whole seconds since 1970. `addedAt` and `changedAt` are the `createdAt` and
  `updatedAt` of the title. A later `addedAt` than before means that the title was removed and added
  again.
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

A place that is sent for a video that is watched already is kept, because it is being watched again.
When a video becomes watched, here or by a tick on the website, its place goes.

For the title:

- **One that is not in the account yet** is added, if a video of it is watched or has a place.
  Otherwise it is left out, so nothing is added only to say that it was not watched. A series that
  is added this way has its alerts for new episodes on.
- **Its state** follows. A movie: watched, or else currently watching while it has a place, or else
  want to watch. A series: as TrackIt works it out today from the number of watched episodes, and
  also currently watching while an episode has a place.
- `updatedAt` changes only when something changed.

## Notifications of new episodes

There is one switch for each series and one list, both in the account. Forgaya shows and changes the
same ones as the website, and keeps no list of its own.

**The switch.** `GET /api/sync` has `"canNotify": true` beside `user` and `items`, and every series
in `items` has `"notify": true` or `false`. When `canNotify` is missing, the website is older: show
no switch. To change it, send the title in `POST /api/sync` with `"notify": true` or `false`.
`videos` can then be empty:

```json
{
  "changes": [
    {
      "tmdbId": 202,
      "mediaType": "tv",
      "title": "Northern Lights",
      "notify": false,
      "videos": []
    }
  ]
}
```

- Every series in `items` also has its `"title"` and `"posterPath"` (or `null`), as the account has
  them, in both `GET` and `POST`. So a series without files on the computer has a name for its
  switch. Movies have neither, and an older website leaves them out.
- It sets the switch to that value. Left out, everything is as today: a series that is started gets
  it on.
- A series that is not in the account, and that no video adds, is left out of the answer. The
  website has the switch only for titles on the lists, too.
- It is refused for a movie, with 400.

**The list.** All three calls need the cookie.

| Call                                               | Does                                                    |
| -------------------------------------------------- | ------------------------------------------------------- |
| `GET /api/notifications`                           | The newest 50, and how many are unread in all           |
| `POST /api/notifications` with `{ "id": "..." }`   | Marks one as read. With `{}` it marks all               |
| `DELETE /api/notifications` with `{ "ids": [..] }` | Deletes these, at most 500. With `{ "all": true }`, all |

```json
{
  "success": true,
  "data": {
    "unreadCount": 1,
    "notifications": [
      {
        "_id": "6770c0ffee0123456789abcd",
        "type": "new_episode",
        "title": "New Episode: Northern Lights",
        "message": "Season 2, Episode 1 \"Quiet Water\" is now available.",
        "link": "/title/tv/202",
        "tmdbId": 202,
        "seasonNumber": 2,
        "episodeNumber": 1,
        "episodeName": "Quiet Water",
        "read": false,
        "createdAt": "2026-12-30T08:00:12.000Z"
      }
    ]
  }
}
```

- `createdAt` is a time in text here, not seconds. `seasonNumber`, `episodeNumber` and `episodeName`
  are missing on notifications from before this version, and `tmdbId` on one that is about no title.
- **401 and 503** mean the same as for `/api/sync`. The live version still answers 200 with an empty
  list to a sign-in that ended, so ask only after `/api/sync` said `canNotify`.
- Reading or deleting one that is gone already is no error.
- **On Windows:** show each `_id` once, only while it is unread, and none from before the first time
  that Forgaya asked. The website makes them once a day, so asking together with the sync is enough.

What Forgaya does with it:

- **It asks** right after every sync. While its window is closed it syncs every 15 minutes.
- **What the viewer changes** goes to the website first, and only then shows here. Without the
  internet nothing changes, and Forgaya says so.
- **On the desktop** a notification comes with the poster, if there is one here. More than three at
  once become a single one. Pressing it opens the page Notifications. The switch for it is in
  Settings and belongs to this computer alone.

## Taking a wrong title out again

**State:** Forgaya is ready for it, and TrackIt does not have it yet. Until then the marks go, and
the title stays in the list without them.

When the viewer corrects a wrong match, the marks that Forgaya put on the wrong title have to go
from the account, and so has the title, if Forgaya added it. What the viewer did there on the
website stays.

- **`GET /api/sync`** says that it can do this, with `"canRemove": true` beside `user` and `items`.
- **A title in `POST /api/sync`** can have `"remove": true`. Its `videos` are saved first, as
  always. Then the title is removed, if nothing is left in it: it is not watched, no episode is,
  there is no place, no rating, and it is not dropped or on hold. If something is left, it stays,
  and that is no error. The answer leaves out a title that was removed.

Forgaya sends `remove` only for a title that was not in the account before Forgaya added it.

## Both calls

- **No sign-in, or one that ended:** 401 with `UNAUTHORIZED`.
- **The database can not be reached, or a title is being changed from many places at once:** 503
  with `SERVICE_UNAVAILABLE`, and never 401. Otherwise a short problem would sign everyone out.
- A sign-in with less than 15 days left is renewed to 30 days.

- **A body that is not right** is refused whole, with 400 and `VALIDATION_ERROR`. All numbers are
  whole, a `length` is more than 0, a movie has one video without numbers, and an episode has both
  numbers.
- **A `POST` that fails in the middle** with 503 may have saved some of its titles. Sending it again
  is safe.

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
- **`yearRange`** is one year for a movie and for a series that goes on, two for one that ended, and
  empty text when the year is not known. `posterPath` can be `null`.
- **A title that was removed in TrackIt** keeps its marks here, and is not sent. When the viewer
  watches it again, it goes back with all its marks.
- **A file with two episodes** counts as watched there for both. It becomes watched here when both
  are.
- **A title that TMDB does not know**, or that waits for the viewer’s help, stays on the computer
  until it is matched.
