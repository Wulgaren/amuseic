# Audio quality and effects

## Streaming quality

Settings expose AAC, Lossless and Hi-Res Lossless quality choices, plus
**Dolby Atmos** and **Dolby Passthrough** (AC-3 / E-AC-3 IEC 61937 passthrough
to compatible receivers) options. The player can show a format badge when the
stream reports Lossless, Dolby Atmos or related audio metadata.

Signing in with your Apple Account (the default sign-in method) unlocks native
Lossless and Hi-Res Lossless playback, which is off by default and can be
enabled in **Settings → Playback**. If you sign in via **Apple Music Web**
instead, Lossless playback requires connecting AMuseic to the
[Apple Music Android Wrapper](https://github.com/SyngUp/wrapper) in Settings →
Integrations because of web API DRM restrictions, whereas **Dolby Atmos** works
on both Apple Account and Apple Music Web (MusicKit + Widevine) sign-in.
Selecting a quality does not guarantee that every track will be delivered in
that format; availability depends on the Apple Music item, account, storefront
and playback device.

## Equalizer

The equalizer has ten adjustable bands and presets including Flat, Acoustic,
Bass Booster, Bass Reducer and Classical. It also exposes preamp, spatializer,
bass boost and clarity controls. Changes are applied by the playback backend.

## Other audio settings

- **Sound Check** adjusts perceived loudness using the track's loudness data.
- **Gapless playback** controls gapless transitions between tracks.
- **Crossfade** can be off, automatic or manual. Manual duration is adjustable
  in Settings.

The effect of these options can vary with the source stream and playback
backend.
