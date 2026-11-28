# Contributing to AMuseic

Thanks for your interest in improving AMuseic. This guide covers the local
development workflow and the information that helps maintainers review a
change.

## Development setup

AMuseic is a Rust 2024 workspace with a Qt 6/QML desktop application. Install:

- Rust and Cargo with Rust 2024 edition support.
- Qt 6.7 or newer, including Qt Quick/QML, Qt Multimedia and Qt Shader Tools.
- Qt's `qmake6` (or Qt 6 `qmake`) and `qsb` shader compiler.
- A C++ compiler.

Run the prerequisite check:

```sh
./build.sh doctor
```

When Qt tools are not found automatically, set their paths:

```sh
QMAKE=/path/to/qmake6 QSB_PATH=/path/to/qsb ./build.sh build
```

For distribution-specific Qt package hints, see `build.sh`. macOS and Linux
builds/bundling are covered by `build.sh`, Windows builds/bundling are covered
by `build.ps1`, and `.github/workflows/` runs automated CI, nightly prereleases,
and tagged releases across all three platforms.

## Project structure

| Path | Purpose |
|---|---|
| `crates/amuseic-app` | `Amuseic` binary, Qt/QML UI, Rust-to-QML bridge and macOS integration |
| `crates/amuseic-auth-helper` | Sign-in webview helper |
| `crates/amuseic-api` | Apple Music API client and endpoint models |
| `crates/amuseic-musickit` | Account/session state, player controller and queue |
| `crates/amuseic-playback` | Streaming, decoding, audio processing and media controls |
| `crates/amuseic-lyrics` | Lyrics parsing, synchronization, romanization and Qt renderer |
| `crates/amuseic-core` | Shared models, routing, artwork and internationalization |
| `assets/` | Icons, localization resources and keyboard artwork |
| `bundle/`, `scripts/` | Desktop bundle metadata and build/bundle helpers |
| `docs/` | User guides and architecture documentation |

## Code style

- Format Rust changes with `cargo fmt --all`.
- Check formatting with `cargo fmt --all -- --check`.
- Run Clippy with `cargo clippy --workspace --all-targets -- -D warnings`.
- Follow the surrounding Rust, QML and C++ conventions. Keep changes focused
  and avoid adding comments for self-explanatory code.
- Add or update tests for behavior changes. For user-facing changes, update the
  directly related guide.

## Tests and checks

The repository build helper provides:

```sh
./build.sh test
./build.sh check
```

`./build.sh test` currently selects the core, API, lyrics, MusicKit and playback
crates. `./build.sh check` checks the app and authentication helper and runs
`qmllint` when it is installed. The current helper does not make QML lint
failures fatal, so review its output rather than relying only on its exit code.

For targeted Rust tests, use Cargo, for example:

```sh
cargo test -p amuseic-core
cargo test -p amuseic-api
cargo test -p amuseic-lyrics
cargo test -p amuseic-musickit
cargo test -p amuseic-playback
cargo test -p amuseic-auth-helper
```

The application depends on Qt build tools. A change to QML should be checked
with the Qt tools available on the target platform.

## Commit messages

Use Conventional Commits where practical:

```text
feat(lyrics): add a lyric display option
fix(queue): preserve current item after reorder
docs: clarify Linux build prerequisites
```

Common types include `feat`, `fix`, `docs`, `refactor`, `test`, `build` and
`chore`. Keep the subject concise and describe the user-facing result where
possible.

## Fork, branch and pull request

1. Fork the repository and create a focused branch from the default branch.
2. Make a small, reviewable change. Keep unrelated formatting or cleanup out of
   the diff.
3. Run the relevant formatter, tests and checks; include the results in your
   pull request.
4. Push your branch and open a pull request against the default branch.
5. Explain the problem and solution, link related issues, and add screenshots
   or a short recording for visible UI changes.

## Pull request checklist

- [ ] The change addresses one clear problem or feature.
- [ ] User-facing behavior and any limitations are documented.
- [ ] Rust is formatted and relevant tests/checks have been run.
- [ ] UI changes include before/after screenshots or a short recording.
- [ ] No credentials, account tokens, personal data or generated model files
  are included.
- [ ] New dependencies and platform-specific behavior are explained.

## Reporting bugs and requesting features

Use the issue templates in `.github/ISSUE_TEMPLATE/`. For a bug, include the
operating system, app/build version, steps to reproduce, expected and actual
behavior, and relevant logs with personal information removed. For a feature
request, describe the user need and a suggested behavior.

Please do not paste Apple account tokens, credentials, private library data or
other secrets into an issue.

## Code of Conduct

Participation in the AMuseic community follows the
[Contributor Covenant, version 2.1](https://www.contributor-covenant.org/version/2/1/code_of_conduct/).
