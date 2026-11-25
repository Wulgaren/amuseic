# Architecture

AMuseic is organized as a Rust workspace. The desktop interface is written in
Qt Quick/QML and communicates with Rust through `cxx-qt`.

## Workspace map

```mermaid
flowchart TD
    UI["amuseic-app<br/>Qt 6 / QML interface"] --> BR["Rust ↔ QML bridge"]
    BR --> CORE["amuseic-core<br/>models, routing, i18n"]
    BR --> API["amuseic-api<br/>Apple Music requests"]
    BR --> MK["amuseic-musickit<br/>account, controller, queue"]
    MK --> API
    MK --> PB["amuseic-playback<br/>streaming, decode, DSP"]
    UI --> LY["amuseic-lyrics<br/>parse, sync, YouLy view"]
    MK --> LY
    AUTH["amuseic-auth-helper<br/>authorization webview"] --> MK
    ASSETS["assets / bundle / scripts"] --> UI
```

## Main runtime flow

```mermaid
sequenceDiagram
    actor Listener
    participant UI as Qt/QML app
    participant Bridge as Rust bridge
    participant Account as MusicKit session
    participant API as Apple Music API
    participant Playback as Playback backend

    Listener->>UI: Sign in or browse
    UI->>Bridge: Invoke an app action
    Bridge->>Account: Read authorization/session state
    Bridge->>API: Load catalog, library or search data
    API-->>Bridge: Return decoded resources
    Bridge-->>UI: Update QML properties and models
    Listener->>UI: Start playback
    UI->>Bridge: Play selected item
    Bridge->>Account: Resolve authorized media
    Account->>Playback: Load stream and metadata
    Playback-->>UI: Playback events and position
```

## Components

- **`amuseic-app`** owns the application entry point, QML pages and overlays,
  shared state bridges, settings access and platform integration.
- **`amuseic-core`** contains common models, route handling, artwork helpers and
  localization.
- **`amuseic-api`** provides the HTTP client, endpoint operations and response
  models used by browsing, search, library and account actions.
- **`amuseic-musickit`** coordinates account credentials, storefront,
  playback, queue state and item resolution.
- **`amuseic-playback`** handles native HLS playback, decoding, media controls,
  audio effects and video support. Platform-specific code includes macOS
  integration and optional hardware acceleration paths.
- **`amuseic-lyrics`** parses and synchronizes timed lyrics, applies optional
  romanization and provides the Qt lyrics renderer used by the app.
- **`amuseic-auth-helper`** hosts the Apple authorization flow in a separate
  webview executable.

## Build and resources

`crates/amuseic-app/build.rs` invokes Qt's build tooling, compiles shader
resources with `qsb`, packages icons and registers QML files. The app entry
point is `crates/amuseic-app/src/main.rs`. The root `build.sh` wraps Cargo and
Qt discovery; `scripts/bundle-macos.sh` assembles the macOS `.app` bundle.

## Platform boundaries

The build helper documents macOS and Linux. macOS-specific code configures
native menus and windows and can use CoreML for Sing Mode. Linux has Qt and
playback support paths in the source, but this repository does not contain a
Linux bundler. Windows is not listed as a supported application target by the
build helper.

## Data and external services

The app contacts Apple Music services for account, catalog, library and
playback resources. When enabled, external lyrics lookup contacts its configured
providers. Sing Mode obtains its model from the configured download endpoint
and stores it in the application cache. See [Configuration](configuration.md)
for local settings and credential locations.
