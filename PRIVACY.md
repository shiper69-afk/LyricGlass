# LyricsGlass Privacy Policy

**Publisher:** Shiperverse Labs  
**Last updated:** December 2, 2026  
**Web version (Microsoft Store URL):** <https://shiper69-afk.github.io/LyricsGlass/privacy.html>

LyricsGlass is a Windows desktop overlay that shows lyrics timed to music playback. This policy describes what data the app uses, where it is stored, and what leaves your device.

## Summary

- **No user accounts** and **no login** to Spotify or any lyrics service.
- **No telemetry, analytics, or advertising** in the application.
- **No personal data collection** by Shiperverse Labs — we do not operate servers that receive your data.
- Lyrics and playback metadata stay on your PC except when the app **contacts third-party lyrics websites** (see below).

## Data on your computer

LyricsGlass stores files only under **`%LOCALAPPDATA%\LyricsGlass\`** on Windows:

| Location | Contents |
| --- | --- |
| `lyrics-cache.sqlite3` | Cached lyric responses, app settings (e.g. lyrics source, UI preferences), and per-track sync offset values |
| `logs\lyricsglass-*.log` | Optional diagnostic log (startup, media sync, errors) on your machine |
| `wallpaper.log` | Optional wallpaper-mode diagnostics |

The NSIS installer may place `lyricsglass.exe` under `%LOCALAPPDATA%\LyricsGlass\`; portable and Store installs use other paths, but **app data still uses the folder above**.

You can delete this folder to remove local data. The Windows uninstaller can remove app data if you select that option.

## Playback information (local only)

LyricsGlass reads the **now playing** title, artist, album, duration, and position from **Windows Global System Media Transport Controls (GSMTC)**—for example when Spotify desktop is playing. This happens **on your PC** through Windows APIs. LyricsGlass does **not** call the Spotify API and does **not** access your Spotify account.

The optional **visualizer** uses **WASAPI loopback** to analyze system audio locally. Audio is **not** recorded to disk and **not** sent over the network for the visualizer.

## Network requests (third-party lyrics)

To show lyrics, LyricsGlass may send **HTTP(S) requests** to public lyrics services. Requests are triggered when you play music and typically include **song title, artist name, album title, and/or duration** needed to find matching lyrics—not your name, email, or Windows username.

| Service | Purpose | Endpoints (representative) |
| --- | --- | --- |
| [LRCLIB](https://lrclib.net) | Synced lyrics lookup | `https://lrclib.net/...` |
| NetEase Cloud Music (unofficial APIs) | Optional lyrics/YRC when enabled in settings | `https://music.163.com/...`, `https://interface.music.163.com/eapi/...` |
| [Shironet](https://shironet.mako.co.il) | Hebrew plain-text fallback (Auto mode) | `https://shironet.mako.co.il/...` |

Each request uses a static **User-Agent** identifying the app and its public source repository. Responses are cached locally in SQLite for a limited time to reduce repeat requests.

These services are **independent third parties** with their own privacy practices. LyricsGlass does not control their servers.

## What we do not collect

Shiperverse Labs does **not**:

- Operate cloud backends that receive your music library or listening history
- Collect analytics, crash reports, or usage statistics through built-in SDKs
- Sell or share user data

## Children

LyricsGlass is a general-purpose lyrics utility and is not directed at children under 13. We do not knowingly collect personal information from children.

## Changes

We may update this policy when app behavior changes. The current text lives in the repository at [`PRIVACY.md`](PRIVACY.md) and [`docs/privacy.html`](docs/privacy.html).

## Contact

For privacy questions or requests, open an issue on GitHub (no separate support email):

**<https://github.com/shiper69-afk/LyricsGlass/issues>**