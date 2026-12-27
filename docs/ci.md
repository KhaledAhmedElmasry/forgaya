# CI/CD

The workflows are written, and **switched off until version 1 is finished**. This is the
owner’s decision. Until then the same commands are run by hand before every pull request.

| Workflow                        | Does                                            |
| ------------------------------- | ----------------------------------------------- |
| `.github/workflows/ci.yml`      | Every check and test                            |
| `.github/workflows/release.yml` | Builds the installer and attaches it to the run |

“Switched off” means that `workflow_dispatch` is their only trigger, so nothing starts them
except a person pressing **Run workflow**. They need a runner that does not exist yet, so
please do not press it.

## Switching them on, after version 1

1. **Set up the runner.** In the repository, open Settings, Actions, Runners, then
   **New self-hosted runner**, and choose Windows. Give it the extra label `forgaya`.
   The computer also needs Git, [Rust](https://rustup.rs) and Microsoft’s C++ Build Tools.
2. **Try them once.** In Actions, run CI by hand and see it pass.
3. **Add the triggers.** In `ci.yml`, replace the `on:` part with:

   ```yaml
   on:
     pull_request:
       branches: [develop, main]
     push:
       branches: [develop, main]
     workflow_dispatch:
   ```

   In `release.yml`:

   ```yaml
   on:
     push:
       tags: ['v*']
     workflow_dispatch:
   ```

4. **Protect the branches.** Require the CI check on `develop` and `main`.

> [!WARNING]
> Before the repository becomes public, move these jobs to GitHub’s own computers or remove
> the runner. On a public repository, a stranger’s pull request could run code on the
> owner’s PC.
