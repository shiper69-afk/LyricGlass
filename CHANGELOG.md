# Changelog

All notable user-facing changes to LyricsGlass are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and version lines align with squash-merged release pull requests where applicable.

## [0.10.0] - 2026-12-02

### Changed

- **Product rename** from LyricGlass to **LyricsGlass** everywhere users and builds see it: app title, `lyricsglass.exe`, NSIS/portable/release asset names, npm/Cargo package names, Tauri `productName`, docs, and privacy policy. Microsoft Store MSIX identity (`ShiperverseLabs.LyricsGlass`, publisher CN) is unchanged.
- **App data** now lives under `%LOCALAPPDATA%\LyricsGlass\`. On first launch, if the old `%LOCALAPPDATA%\LyricGlass\` folder exists and the new one does not, settings and cache are copied over (legacy folder kept). HKCU **Run** autostart entries and Start Menu shortcuts that still pointed at `lyricglass.exe` are updated to the new binary path.
- **GitHub repository** URL paths updated to `shiper69-afk/LyricsGlass` (GitHub redirects the old repo name; enable GitHub Pages on the renamed repo so `https://shiper69-afk.github.io/LyricsGlass/privacy.html` stays live).

### Notes

- **NSIS upgrade**: installers keyed on product name **LyricsGlass** register a new uninstall entry and default install dir `%LOCALAPPDATA%\LyricsGlass\`. An existing **LyricGlass** NSIS install under `%LOCALAPPDATA%\LyricGlass\` is not removed automatically; uninstall the old listing or remove that folder if you no longer need it. App data migration still runs from the old data folder on first launch of the new build.

## [0.9.4] - 2026-12-02

### Changed

- **Microsoft Store identity** in `src-tauri/gen/windows/bundle.config.json`: `ShiperverseLabs.LyricsGlass`, publisher `CN=926C0316-3275-4436-94B5-A49E242EAB69`, Store display name **LyricsGlass** (reserved product name; in-app binary remains LyricsGlass).
- **Distribution docs**: Microsoft Store is the active signing path; SignPath Foundation enrollment is documented as inactive (rejected 2026-12-02); Release workflow SignPath gating unchanged.

## [0.9.3] - 2026-12-02

### Added

- **Microsoft Store MSIX** packaging via `@choochmeque/tauri-windows-bundle`; Partner Center identity placeholders live in `src-tauri/gen/windows/bundle.config.json` with Store logos from the Glass Orb app icon.
- **Release** workflow (`.github/workflows/release.yml`) attaching NSIS installer, versioned portable EXE, and MSIX to GitHub Releases.
- Optional **SignPath Foundation** signing for installer and portable EXE when repository secrets/variables are configured; otherwise unsigned release artifacts are published as today.
- [`docs/SIGNING.md`](docs/SIGNING.md) with Store submission, SignPath enrollment, and the project **code signing policy**.
- **Privacy policy** ([`PRIVACY.md`](PRIVACY.md), [`docs/privacy.html`](docs/privacy.html)) for Microsoft Store and GitHub Pages.

### Changed

- Windows CI uploads an MSIX artifact alongside the NSIS installer and portable binary.

## [0.9.2] - 2026-11-22

### Added

- **Startup splash**: one-shot Shiperverse Labs animation (2.6 s) on a dark `#161220` window before the lyrics overlay appears; GSMTC and lyrics work start in the background without waiting for the splash. The splash WebView is created only for real launches (skipped when `CI=true`, smoke diagnostics, or `LYRICSGLASS_SKIP_SPLASH`). The 720×1080 artwork is letterboxed with `object-fit: contain` so the wordmark is not clipped at high DPI.
- **About** settings tab with Shiperverse Labs branding and copyright.

### Changed

- Windows installer and app metadata list **Shiperverse Labs** as publisher; copyright `(C) 2026 Shiperverse Labs`.

## [0.9.1] - 2026-11-19

[#11](https://github.com/shiper69-afk/LyricsGlass/pull/11)

### Fixed

- **Lyrics source isolation**: **NetEase only** never calls LRCLIB or Shironet; **LRCLIB only** never calls NetEase (Shironet stays **Auto**-only for Hebrew).
- Empty and error text names the **chosen source** and reason (for example `No lyrics on NetEase (no match)`, `NetEase unavailable (request failed)`), instead of surfacing another provider’s message.
- **NetEase search**: dual queries (`title artist` and title alone), merge top candidates, and **eapi `cloudsearch/pc`** fallback when overseas **web search** returns the encrypted `abroad` payload instead of song JSON.
- **Matcher**: ±3 s duration by default; ±8 s when normalized title and artist match exactly; never accept title/artist mismatch; prefer closest duration.
- **Diagnostics**: step-by-step **`lookupTrace`** for NetEase lookups (query, candidate counts, rejection reasons, YRC present).

### Added

- Release packaging continues **0.9.0** features below; this patch is recommended over **0.9.0** for overseas NetEase and single-source modes.

## [0.9.0] - 2026-11-18

[#11](https://github.com/shiper69-afk/LyricsGlass/pull/11) (development tag; shipped to users as **0.9.1**)

### Added

- **NetEase Cloud Music** as an optional lyrics provider: web search + eapi `song/lyric/v1` for **YRC** word-level lyrics, converted to enhanced LRC for karaoke.
- **Lyrics source** setting (General tab): **Auto** (NetEase when strict match, else LRCLIB, then Shironet), **LRCLIB only**, **NetEase only**; persisted in SQLite; changing it reloads the current track.
- Strict title/artist/duration matching so the wrong song is never shown.
- **Source badge** on the lyrics overlay and matching diagnostics label when lyrics are shown (`NetEase · word`, `LRCLIB`, `estimated`, `Shironet`); hidden when no lyrics.

### Changed

- Karaoke uses real YRC word timestamps when available; sync offset (+600 ms built-in + user slider) applies the same way for all providers.

## [0.8.2] - 2026-11-16

[#9](https://github.com/shiper69-afk/LyricsGlass/pull/9)

### Added

- Five visualizer styles: **Warp** (starfield), **Mirror**, **Tunnel**, **Matrix**, **Terrain**, with tile icons in the Visualizer tab.
- JavaScript **beat fallback** detector when Rust beat flags are sparse.

### Fixed

- **Particles** visualizer now spawns continuously from level and frequency bands and bursts on beats (Rust beat flag or JS fallback); previously it relied almost entirely on rare Rust beat pulses, so the mode looked empty.

### Changed

- Visualizer picker expanded to **11 tiles** (10 styles + Off); grid scrolls in the settings popover at typical DPI.

## [0.8.1] - 2026-11-16

[#8](https://github.com/shiper69-afk/LyricsGlass/pull/8)

### Added

- First shipped **music visualizer**: WASAPI loopback, Rust FFT/bands/beat detection, canvas renderer (Bars, Wave, Radial, Particles, Aurora).

### Changed

- Full-viewport canvas behind lyrics; stronger defaults (intensity, opacity); lyric shadow and active-line scrim for readability on wallpaper.

## [0.8.0] - 2026-11-16

Same release train as [#8](https://github.com/shiper69-afk/LyricsGlass/pull/8): visualizer feature branch and CI/portable builds labeled **v0.8.0** during development; user-facing **0.8.1** adjustments landed before merge to `main`.

### Added

- Visualizer settings tab, intensity and opacity controls, idle/pause behavior when not playing.

## [0.7.2] - 2026-11-16

[#7](https://github.com/shiper69-afk/LyricsGlass/pull/7)

### Added

- **Font chooser** with bundled Google Fonts (offline woff2).
- **Settings tabs**: General, Bouncer, Font.

### Fixed

- **Window-mode startup** (wallpaper preference cleared on launch).
- Tray and **second-launch focus** handoff improvements.
- Single-instance smoke coverage in CI.

## [0.6.11] - 2026-11-15

[#6](https://github.com/shiper69-afk/LyricsGlass/pull/6)

### Added

- **Wallpaper mode**: attach lyrics surface behind desktop icons (WorkerW), sync with separate wallpaper webview.

### Fixed

- Full-screen lyrics layout and media/heartbeat stability on wallpaper attach.

## [0.6.7] - 2026-11-15

Release tags between wallpaper work and v0.7.2 included media watcher (MTA), watchdog, deferred wallpaper startup, single-instance plugin, and CI smoke hardening (see intermediate `cursor/*` branches merged toward [#6](https://github.com/shiper69-afk/LyricsGlass/pull/6) / [#7](https://github.com/shiper69-afk/LyricsGlass/pull/7)).

## [0.6.1] - 2026-11-15

### Added

- Built-in **+600 ms** GSMTC sync lag compensation (slider `0` still applies this offset via `effectiveSyncOffsetMs`).

## [0.5.1] - 2026-11-15

[#5](https://github.com/shiper69-afk/LyricsGlass/pull/5)

### Added

- **Shironet** Hebrew lyrics fallback when LRCLIB has no match.
- **RTL** lyric layout; karaoke ball waits through the last word on a line.

## [0.5.0] - 2026-11-15

Phase 3 feature set shipped with [#5](https://github.com/shiper69-afk/LyricsGlass/pull/5).

## [0.4.3] - 2026-11-15

[#4](https://github.com/shiper69-afk/LyricsGlass/pull/4)

### Added

- **12 karaoke bouncers**, ball-led highlight, smooth line scroll, idle bounce.
- Playwright e2e for bouncer/karaoke flows.

## [0.4.0] - 2026-11-15

Karaoke bouncer milestone on the path to [#4](https://github.com/shiper69-afk/LyricsGlass/pull/4).

## [0.3.2] - 2026-11-15

[#3](https://github.com/shiper69-afk/LyricsGlass/pull/3)

### Added

- Phase 2 **karaoke ball** and word timing.

### Fixed

- NSIS uninstall when the app is not running (custom installer script; targeted `taskkill`).

## [0.2.4] - 2026-11-15

[#2](https://github.com/shiper69-afk/LyricsGlass/pull/2)

### Added

- Phase 1: LRCLIB synced lyrics overlay, opacity and timing controls, always-on-top, diagnostics, SQLite cache.

## [0.2.3] - 2026-11-15

Initial Phase 1 merge versioning for [#2](https://github.com/shiper69-afk/LyricsGlass/pull/2).

## [0.1.1] - 2026-11-14

[#1](https://github.com/shiper69-afk/LyricsGlass/pull/1)

### Added

- Phase 0 spike: Tauri shell, GSMTC Spotify listener, transparent overlay, WorkerW wallpaper proof-of-concept, startup logging.

[0.9.2]: https://github.com/shiper69-afk/LyricsGlass/compare/1565ae3...HEAD
[0.9.1]: https://github.com/shiper69-afk/LyricsGlass/compare/4b10873...1565ae3
[0.9.0]: https://github.com/shiper69-afk/LyricsGlass/compare/5908ccd...4b10873
[0.8.2]: https://github.com/shiper69-afk/LyricsGlass/compare/bed7c26...5908ccd
[0.8.1]: https://github.com/shiper69-afk/LyricsGlass/compare/20ac75d...bed7c26
[0.7.2]: https://github.com/shiper69-afk/LyricsGlass/compare/cdb7b81...20ac75d
[0.6.11]: https://github.com/shiper69-afk/LyricsGlass/compare/597fdf8...cdb7b81
[0.5.1]: https://github.com/shiper69-afk/LyricsGlass/compare/8501723...597fdf8
[0.4.3]: https://github.com/shiper69-afk/LyricsGlass/compare/0abc986...8501723
[0.3.2]: https://github.com/shiper69-afk/LyricsGlass/compare/489554e...0abc986
[0.2.4]: https://github.com/shiper69-afk/LyricsGlass/compare/aa7a831...489554e
[0.1.1]: https://github.com/shiper69-afk/LyricsGlass/releases/tag/v0.1.1