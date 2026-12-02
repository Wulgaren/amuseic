# Troubleshooting

## Build cannot find Qt

Run:

```sh
./build.sh doctor
```

Install Qt 6.7 or newer, including Qt Quick/QML, Qt Multimedia and Qt Shader
Tools. If discovery still fails, point the build helper at the correct Qt 6
executable:

```sh
QMAKE=/path/to/qmake6 ./build.sh doctor
QMAKE=/path/to/qmake6 QSB_PATH=/path/to/qsb ./build.sh build
```

The helper's Linux package hints are in [Installation](installation.md).

## Shader build fails

The app build compiles shaders with Qt's `qsb` tool. Install the Qt Shader
Tools component (Qt 6.7+) or set `QSB_PATH` to the matching executable. Check
that `qmake` and `qsb` come from compatible Qt installations.

## Sign-in does not complete

Confirm that the sign-in webview can reach Apple authorization services, then
retry. If the flow remains unavailable, the sign-in dialog provides a manual
Media User Token import option. Keep the token private. Remove and re-add the
account only if necessary; signing out clears the app's authorized session.

## Playback does not start

Check that you are signed in, that your Apple Music subscription is active for
subscription content, and that the item is available in your storefront.
For Lossless or Dolby Atmos playback, verify that the Apple Music Android
Wrapper is running and configured in Settings → Integrations. Playback quality
and supported media can vary by content and device. If a problem persists,
include the app version, platform, item type and a redacted error message in a
bug report.

## Cast devices do not appear

Ensure your computer and the target speaker or TV are on the same local
network, and that your firewall allows mDNS (UDP 5353) and SSDP (UDP 1900)
discovery as well as incoming connections to the local cast audio server. Open
the **Speakers & TVs** picker in the player bar and refresh the scan.

## Sing Mode is unavailable

Open Settings → Playback and check the status shown below Sing Mode. First-time
setup needs a network connection to download the model and enough local storage
to cache it. Try a different listed backend if the selected backend cannot
load the model on your system. Remove the model cache from Settings → Advanced
to retry a fresh setup.

## Lyrics are missing

Not every item has lyrics or translations. Check that the lyrics panel is open
and try enabling external lyrics in Settings. External providers must be
reachable; results and timing can differ by source.

## Settings do not appear to persist

Check that the settings directory is writable. See
[Configuration](configuration.md) for the path used by your platform. Avoid
editing the JSON file while AMuseic is running.

## QML lint reports errors but `./build.sh check` succeeds

The current build helper does not propagate `qmllint` failures and only passes
Main, page and component QML files to the linter. Review the command output and
run the appropriate Qt lint tool directly for the affected file.
