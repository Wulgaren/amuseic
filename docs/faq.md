# Frequently asked questions

## Is AMuseic made by Apple?

No. AMuseic is an independent, unofficial project and is not affiliated with,
endorsed by or sponsored by Apple Inc.

## Do I need an Apple Music subscription?

An Apple account is needed to sign in, and an active Apple Music subscription
is required for subscription playback. The availability of individual content
and features depends on Apple Music and the account's storefront.

## What does Sing Mode do?

Sing Mode uses audio processing to lower the vocal component of the current
track. It is not a separate karaoke catalog and cannot guarantee that vocals
will be fully removed. See [Sing Mode](features/sing-mode.md).

## Why is a Sing Mode download needed?

The vocal-separation model is downloaded and cached the first time Sing Mode is
enabled. The model can be removed in Settings → Advanced.

## Why are lyrics missing or not synchronized?

Lyrics and their timing depend on the selected track and available lyric
source. Try enabling external lyrics in Settings → Appearance/lyrics options
and check whether romanization or translation is available for that track.

## Where are preferences and credentials stored?

Preferences are stored in the platform-specific settings path described in
[Configuration](configuration.md). Credentials use the platform keychain when
available, with an encrypted fallback file.

## Which operating systems are supported?

The build helper documents macOS and Linux. macOS bundling is automated.
Windows is not documented as a supported application target.

## Where can I download a release?

The repository does not currently provide a verified release-download link.
Use the build-from-source instructions in [Installation](installation.md).
