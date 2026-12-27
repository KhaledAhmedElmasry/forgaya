# CI/CD

The workflows are written, and **switched off until version 1 is finished**. This is the owner’s
decision. Until then the same commands are run by hand before every pull request.

| Workflow                        | Does                                            |
| ------------------------------- | ----------------------------------------------- |
| `.github/workflows/ci.yml`      | Every check and test                            |
| `.github/workflows/release.yml` | Builds the installer and attaches it to the run |

They run on **GitHub’s own Windows machines**, never on the owner’s PC. On a public repository,
anyone can open a pull request, and its code must not reach a personal computer. Never set `runs-on`
to `self-hosted` here.

“Switched off” means that `workflow_dispatch` is their only trigger, so only a person with write
access can start them.

## What keeps them safe

- They may only read the repository. A job asks for more only when it needs it.
- They do not use `pull_request_target`, which would run a stranger’s code with the repository’s own
  rights.
- Actions made by others are fixed to one exact commit, with the version beside it.
- They hold no secrets today.

## Switching them on, after version 1

1. **Try them once.** In Actions, run CI by hand and see it pass.
2. **Check every pull request.** In `ci.yml`, replace the `on:` part with:

   ```yaml
   on:
     pull_request:
       branches: [develop, main]
     push:
       branches: [develop, main]
     workflow_dispatch:
   ```

3. **Release from `main` only.** See below.
4. **Protect the branches.** Require the CI check on `develop` and `main`.

## Automatic updates, planned for version 1

The owner wants every push to `main` to reach the people who have the app, without a new download.
This is not built yet.

- The app looks for an update when it opens, and when **Check for updates** is pressed in Settings.
  It asks before it installs anything.
- `release.yml` runs on a push to `main`, builds the installer, signs it, and publishes it with its
  `latest.json` as a release of this repository. The app reads that file.
- The version number must go up with every release, or the app sees nothing new.
- [Tauri’s updater](https://v2.tauri.app/plugin/updater/) accepts only updates signed with one
  private key. **If that key is lost, installed apps can never be updated again.** If it leaks, a
  stranger could sign an update. The owner makes it, keeps a copy outside GitHub, and stores it as a
  GitHub secret that only a release from `main` can read.
- Copies installed before the updater exists must be replaced by hand once.
