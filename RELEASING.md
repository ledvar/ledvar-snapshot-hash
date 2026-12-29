# Releasing `ledvar-snapshot-hash`

The steps for cutting a version, in order. They are written down so that no release depends on
anyone's memory — and the release workflow refuses to draft the page when the order was not followed.

`ledvar-snapshot-hash` is a library: it is distributed on crates.io and nowhere else. A release has no binaries
and no SBOM; what it has on GitHub is a signed tag and a release page with the notes.

## Before the pull request

1. Work on a topic branch cut from `main`. Nothing lands on `main` directly.
2. `CHANGELOG.md` has a section for the version, the section carries the **release date**, and every
   entry in it sits under a heading (`### Added`, `### Changed`, `### Fixed`...). Within a heading,
   what matters most to a user of the crate comes first; housekeeping (CI, lockfile) comes last. The
   section becomes the release page as it is, so read it as that page.
3. `version` in `Cargo.toml` is that version. Before 1.0, a breaking change or a new feature bumps
   the **minor**; a fix bumps the **patch**.
4. No dependency comes from a sibling directory, a git URL or a `[patch]`. Every Ledvar crate this
   one depends on is **already published** — dependencies are released first.

## The pull request

5. Open the pull request against `main`. Every job of the gate must be green: `check`, `msrv`,
   `registry-only`, `audit`.
6. Merge.

## Publishing

7. From an up-to-date `main`:
   ```bash
   git switch main && git pull --ff-only
   cargo publish --locked
   ```
   A published version cannot be replaced, only yanked. If the command ends in a network error after
   `Uploading`, do not run it again: check crates.io first — the upload may have arrived and only the
   answer been lost.
8. Tag **the commit that was published**, signed, and push the tag:
   ```bash
   git tag -s vX.Y.Z -m "ledvar-snapshot-hash X.Y.Z"
   git push origin vX.Y.Z
   ```
9. The `release` workflow runs on the tag and drafts the release page from `CHANGELOG.md`. It stops,
   naming the reason, if the tag is not on `main`, if the tag is not the version in `Cargo.toml`, if
   the changelog section is missing, undated or has an entry above its first heading, or if the
   version is not on crates.io yet.
10. Read the draft under **Releases** and publish it.

## After

11. Check the version on crates.io and on docs.rs.
12. Delete the merged branch.
13. If the version changes what the website says, update it.

## Rehearsing the workflow

A pre-release tag — one with a hyphen, such as `vX.Y.Z-test1` — runs the same workflow without the
crates.io check and marks the draft as a pre-release. Delete the draft and the tag afterwards.

## Repository settings this relies on

- `main` is protected: changes arrive by pull request, and the required checks are named exactly as
  the jobs are (`check`, `msrv`, `registry-only`, `audit`).
- Tags matching `v*` are protected: only an administrator creates, moves or deletes one.
