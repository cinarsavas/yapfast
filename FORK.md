# This fork

[Yapfast](https://github.com/yapfast/yapfast) with a Discord-style `/`
picker: "Frequently Used" first, each app's commands in its own section, and
a rail of app icons beside them. Everything else is upstream's.

## Getting it

Download `Yapfast-…-windows-x64-setup.exe` from this repository's
[Releases](../../releases) and run it. Then open Settings → About and turn on
the update check. From then on, Yapfast looks for updates here at start and
every six hours, and **Update and restart** installs them.

Two things to know:

- Only the installed copy updates itself. The ZIP runs, but it can only point
  you to the release page.
- The installer shares upstream's app id, so it replaces an official
  Yapfast installed with the official installer, and an official installer
  would replace this one. Install only one of them.

## How updates reach it

`.github/workflows/fork-release.yml` runs every six hours:

1. It asks for upstream's latest stable release, such as `v0.4.1`.
2. If this fork hasn't released that upstream version with its current
   commits, `scripts/fork-prepare` checks the upstream tag out and puts this
   branch's own commits on top (the ones upstream's `main` doesn't have).
3. It builds the Windows ZIP the way upstream's Nightly does, makes the
   installer on a Windows runner, and signs `SHA256SUMS.txt` with the
   `FORK_SIGNING_KEY` secret.
4. It publishes `v0.4.1-picker.N`, which the app finds through
   `src/update.rs` and installs only with that signature
   (`packaging/keys/stable.pub`).

**Run workflow** in the Actions tab builds now; tick "force" to build even
when nothing changed. The first build takes about an hour and a half, as it
compiles Skia; later ones reuse it.

If upstream changed the same lines as this fork's commits, the run stops at
`scripts/fork-prepare` and GitHub emails you. Then rebase this branch on
upstream's `main`, fix the conflict, and push:

```sh
git fetch upstream
git rebase upstream/main
git push --force-with-lease
```

GitHub turns off a schedule after 60 days with no commits to the repository;
the Actions tab shows a button that turns it back on.

## Setting it up (once)

1. Turn on Actions in this repository's Actions tab.
2. Make the signing keys and give GitHub the secret, on your own machine, from
   this checkout:

   ```sh
   scripts/fork-keys
   git add packaging/keys
   git commit -m "chore: sign releases with this fork's keys"
   git push
   ```

   The backup key stays in `~/.minisign/yapfast-fork-backup.key`: keep a copy
   somewhere safe. A build that can't check a release's signature won't
   install it.
3. Actions → Fork release → Run workflow.
