# CI/CD

| Workflow                        | Does                                                       | Runs                                       |
| ------------------------------- | ---------------------------------------------------------- | ------------------------------------------ |
| `.github/workflows/ci.yml`      | Every check and test                                       | Before a release, and when started by hand |
| `.github/workflows/release.yml` | Builds the installer, signs it and publishes it as release | On every push to `main`                    |

Checking every pull request stays **switched off until version 1 is finished**. This is the owner’s
decision. Until then the same commands are run by hand before every pull request.

They run on **GitHub’s own Windows machines**, never on the owner’s PC. On a public repository,
anyone can open a pull request, and its code must not reach a personal computer. Never set `runs-on`
to `self-hosted` here.

## What keeps them safe

- They may only read the repository. A job asks for more only when it needs it.
- They do not use `pull_request_target`, which would run a stranger’s code with the repository’s own
  rights.
- Actions made by others are fixed to one exact commit, with the version beside it.
- The signing key is in the environment `release`, which only `main` can use. The job that has it
  can not publish, and the job that publishes does not have it.

## Switching them on, after version 1

1. **Try them once.** In Actions, run CI by hand and see it pass.
2. **Check every pull request.** In `ci.yml`, replace the `on:` part with:

   ```yaml
   on:
     pull_request:
       branches: [develop, main]
     push:
       branches: [develop]
     workflow_call:
     workflow_dispatch:
   ```

3. **Protect the branches.** Require the CI check on `develop` and `main`.

## Automatic updates

Every push to `main` reaches the people who have the app, without a new download.

- Forgaya looks for a newer version when it opens, also from near the clock, and when **Check for
  updates** is pressed in Settings. It asks before it installs anything. After **Later** it asks
  again at the next start.
- `release.yml` tests, builds and signs the installer, and publishes it with `latest.json` as a
  release of this repository. The app reads that file.
- **Raise the version for every release**, in `Cargo.toml` and `package.json`. The workflow stops if
  that version is out already, because installed apps would see nothing new.
- Updating waits while a video plays or while recovery codes are not saved. Before the app closes,
  it syncs what is left.
- Copies up to version 0.9.0 can not update themselves, because the public key was not in them yet.
  They are replaced by hand once.

### The signing key

An installed app accepts only an installer that was signed with one private key, and only as the
version that it was signed for. The public half is `plugins.updater.pubkey` in
`src-tauri/tauri.conf.json`. **While that is empty, the app can not update itself and says so, and
nothing can be released.**

- **If the private key is lost, installed apps can never be updated again.** Everyone would have to
  install a new version by hand.
- **If it leaks, a stranger could sign an update.** Never put it in this repository, a chat or a
  log.

The owner makes it once, on their own computer:

1. Install [Node.js](https://nodejs.org), if it is not there. Then make the key in PowerShell. It
   asks for a new password, twice, and shows nothing while it is typed:

   ```powershell
   npx.cmd @tauri-apps/cli@2 signer generate -w "$HOME\forgaya.key"
   ```

2. Keep a copy of the file `forgaya.key` and its password outside GitHub, in a password manager or
   on a USB stick.
3. On GitHub, in this repository, open Settings, Environments, **New environment**. Name it
   `release` and press **Configure environment**.
4. Under “Deployment branches and tags” choose **Selected branches and tags**, then **Add deployment
   branch or tag rule**. Type `main` and press **Add rule**.
5. Copy the key without showing it:

   ```powershell
   Get-Content "$HOME\forgaya.key" -Raw | Set-Clipboard
   ```

6. Under “Environment secrets” press **Add environment secret** twice: `TAURI_SIGNING_PRIVATE_KEY`
   with what was copied, and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` with the password.
7. Put the content of `forgaya.key.pub` in `pubkey`. That half is public, and may be seen by anyone:

   ```powershell
   Get-Content "$HOME\forgaya.key.pub" -Raw | Set-Clipboard
   ```

`tools/release/latest.ts` checks every installer with that public key before it is published, the
way an installed app does. So a wrong secret stops the release, and not the installed apps.
