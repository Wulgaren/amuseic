# Findings from the repository scan

This list records actionable gaps observed in the source and build metadata. It
is not a promise that every item is scheduled. Priorities are maintainer-facing:
P1 = important, P2 = normal, P3 = small / good first issue.

## Bugs and reliability

| Priority | Finding | Evidence | Suggested fix |
|---|---|---|---|
| P2 | `./build.sh check` can report success when QML lint fails, and does not lint the `chrome`, `overlays` or `singletons` folders. | [`build.sh`](build.sh#L252) | Pass all QML source files to `qmllint` and preserve its exit status; document any intentional exclusions. |
| P2 | The test helper says it runs workspace tests, but invokes tests for only five crates; app and auth-helper tests are not included. | [`build.sh`](build.sh#L240); `crates/amuseic-auth-helper/src/main.rs` contains tests. | Either make the selection and success message explicit, or add suitable app/auth-helper tests to a separate Qt-aware check. |

## Enhancements

| Priority | Finding | Evidence | Suggested fix |
|---|---|---|---|
| P2 | The app has no apparent automated QML/UI test suite. | `crates/amuseic-app/qml/Main.qml:1` is the UI entry point; no corresponding UI test directory or runner is present. | Add focused smoke tests for navigation, player controls and key overlays once a stable Qt test harness is chosen. |
| P2 | Build and test automation is not present in the repository snapshot. | `.github/workflows/` is absent (no line number). | Add CI jobs for formatting, targeted Rust tests, and platform-specific Qt build checks. |

## Documentation and release readiness

| Priority | Finding | Evidence | Suggested fix |
|---|---|---|---|
| P2 | There are no verified prebuilt downloads or release workflow in the repository. | [`README.md`](README.md#L83) has the download placeholder; no release workflow is present. | Publish signed platform packages and replace the README download placeholders with verified release URLs and checksums. |
| P3 | Screenshot and GIF assets for user-facing guides are not established. | [`README.md`](README.md#L15) has the screenshot placeholder; no tracked product screenshot set is present in `docs/`. | Add approved screenshots for the player, library and Sing Mode, with descriptive alt text. |
| P3 | Contact and support channels are not documented. | [Bug report template](.github/ISSUE_TEMPLATE/bug_report.md#L1) has no support contact details. | Choose a public contact channel and add it to the README and issue templates. |

## Good first issues

| Priority | Finding | Evidence | Suggested fix |
|---|---|---|---|
| P3 | Add a small, self-contained test for a documented user interaction in the app. | `crates/amuseic-app/qml/Main.qml:1`; no QML test runner is present. | Select a Qt/QML test harness and add one focused navigation or player-control test. |
| P3 | Add public-ready screenshots with alt text to the feature guides. | [`README.md`](README.md#L15) | Confirm redistribution rights, then add captures for the player, library and Sing Mode. |
| P3 | Make QML lint failures easy to diagnose. | [`build.sh`](build.sh#L252) | Preserve the linter's exit status and include all QML directories in the check. |

## Scan notes

- No TODO/FIXME markers were found in first-party Rust, QML, C++, Objective-C++
  or build scripts during this scan.
- Unsafe Rust and native FFI are present at Qt, C++ and platform integration
  boundaries. Those areas should continue to receive careful review when
  changed.
- Third-party references and model redistribution terms should be verified
  before publishing binaries that include externally sourced assets or models.
