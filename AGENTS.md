# officium

A desktop app that puts together an Episcopal service for a given day, from the Book of Common Prayer (1979), as PDF and DOCX. The plan and its decisions: #1.

## Layout

- `crates/officium-core`: the library: the calendar, the services, typesetting (Typst, embedded)
- `crates/officium`: the Slint GUI, `ui/*.slint`
- `crates/xtask`: the project's own tools (`cargo xtask`): importing the Prayer Book's texts, and checking them
- `packaging/`: what the release workflow wraps around the binary, and the hand-written part of `THIRD-PARTY-NOTICES.txt`

## Tools and checks

- mise pins the toolchain: `mise run` (or `mise run app`) starts the app; `mise run fmt`, `mise run lint`, `mise run test`, `mise run check` (what CI runs on Linux; Windows and macOS run `check:os`, clippy and the tests)
- CI also runs JTarasovic/actions' shared workflows: actionlint and zizmor on the workflows (`mise run lint:workflows`; zizmor's config: `.github/zizmor.yml`), and betterleaks over the history. After changing a workflow: `mise run lint:workflows`
- `mise run prune` (first in `check`) deletes `target/debug` or `target/release` once it's over 20 GB: `scripts/prune-target.sh`, and `.ps1` for Windows; change both
- Linux builds need `libfontconfig1-dev`
- `mise run notices` (in `check`): `THIRD-PARTY-NOTICES.txt` against `Cargo.lock`, and every crate's license against `about.toml`'s accepted list. After changing dependencies or `packaging/notices.txt`: `cargo xtask notices`, and commit the file
- `mise run texts`: the Prayer Book's texts against two transcriptions of the printed book (network; `crates/officium-core/data/bcp/README.md`). After any change to them, settle every difference it reports

## Changes

- A branch per issue (`<issue>-<slug>`), a pull request, squash-merged: the PR title becomes the commit on `main`; `Closes #n` in the body
- Commit messages and PR titles: [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/), `type(scope): summary`. The summary is imperative, starts lowercase and has no full stop: `feat(services): add Evening Prayer, Rite One`
  - Types: `feat` (something new a user can do or see), `fix`, `docs`, `refactor`, `perf`, `test`, `build` (Cargo, mise, `packaging/`), `ci` (workflows), `chore` (version bumps and the rest)
  - Scope, optional: the part it changes: `services`, `texts`, `calendar`, `bible`, `typesetting`, `booklet`, `docx`, `ui`, `xtask`, `release`, `notices`; `deps` is Dependabot's
- `pr-title.yml` checks the PR title against these types and scopes: a new scope goes there too
  - A breaking change (to settings, or a saved file the app reads back): `!` before the colon, and a `BREAKING CHANGE:` footer
  - A version bump: `chore(release): 0.3.0`, with `mise run changelog 0.3.0` (`cliff.toml`): the new version's section of `CHANGELOG.md`, from the `feat`, `fix` and `perf` titles merged since the last tag. Edit it into plain words where a title doesn't read well to a user; the release's notes are that section
- When the work is done and `mise run check` passes, commit, push and open the pull request without asking. Merging is the owner's
- Releases: push a `v*` tag (the version's section must be in `CHANGELOG.md`); `.github/workflows/release.yml` builds Windows, macOS (universal) and Linux and publishes them. It doesn't run on PRs: after changing it or `packaging/`, run it by hand (`gh workflow run release.yml --ref <branch>`), which only builds

## Content rules

- The BCP 1979 text is public domain; nothing from Church Publishing's editions, EOW, LFF or the Book of Occasional Services without permission
- No CEV (or other API.bible) text in the repo: test fixtures use the RV or made-up text
- API.bible's terms, and where the app meets each: [docs/api-bible.md](docs/api-bible.md#how-officium-meets-apibibles-terms). A change to the key, the cache, the lessons' text or what's exported keeps them met
- Hymns: numbers and titles only
