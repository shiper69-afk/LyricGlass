# Code signing and distribution

LyricsGlass ships three Windows artifacts from GitHub Actions:

| Artifact | Purpose |
| --- | --- |
| **MSIX** (`src-tauri/target/msix/`) | Microsoft Store submission (Partner Center re-signs) |
| **NSIS installer** (`LyricsGlass_*_x64-setup.exe`) | Direct download (unsigned from CI/releases unless a signing provider is configured later) |
| **Portable** (`LyricsGlass_<ver>_portable.exe`) | Same binary as `lyricsglass.exe`, renamed for releases |

Settings, lyrics cache, and logs use `%LOCALAPPDATA%\LyricsGlass\` (not the install folder), which keeps NSIS, portable, and MSIX layouts working the same way. The MSIX manifest declares **`internetClient`** and **`runFullTrust`** (added automatically by the MSIX bundler) for GSMTC, tray, always-on-top and wallpaper windows, WASAPI loopback, global shortcuts, and bundled fonts.

---

## Active signing path: Microsoft Store

**As of 2026-12-02**, distribution that avoids SmartScreen / Smart App Control for end users is the **Microsoft Store**: upload the CI-built MSIX to Partner Center; Microsoft re-signs the package after certification.

Partner Center identity is already set in [`src-tauri/gen/windows/bundle.config.json`](../src-tauri/gen/windows/bundle.config.json):

| Field | Value |
| --- | --- |
| Package/Identity/Name (`identifier`) | `ShiperverseLabs.LyricsGlass` |
| Package/Identity/Publisher (`publisher`) | `CN=926C0316-3275-4436-94B5-A49E242EAB69` |
| Store display name (`displayName`) | **LyricsGlass** (reserved Store product name) |
| Publisher display name | **Shiperverse Labs** |

The executable is `lyricsglass.exe` and matches the in-app product name **LyricsGlass**. MSIX `bundle.config.json` identity (`ShiperverseLabs.LyricsGlass`, publisher CN) is unchanged from Partner Center.

**Upgrading from LyricGlass NSIS:** the new installer registers **LyricsGlass** as a separate product (install dir `%LOCALAPPDATA%\LyricsGlass\`, new uninstall entry). Remove the old **LyricGlass** listing or folder if you no longer need it; app settings migrate from `%LOCALAPPDATA%\LyricGlass\` on first launch.

Details: [`src-tauri/gen/windows/README.md`](../src-tauri/gen/windows/README.md).

### Build MSIX locally

```powershell
npm ci
npm run tauri build
npm run tauri:windows:build
```

Output: `src-tauri\target\msix\` (`.msix` or `.msixbundle`).

Sidetest (developer machine):

```powershell
Add-AppxPackage -Path .\src-tauri\target\msix\*.msix
```

### Store submission checklist

1. Bump `version` in `package.json` / `tauri.conf.json` / `Cargo.toml` when preparing a release (MSIX version is **four parts** with the last segment `.0`, e.g. `0.9.3.0`).
2. Run CI or local MSIX build; download the MSIX from the **Windows build** artifact or a **Release** workflow run.
3. In Partner Center → **Packages**, upload the `.msix` / `.msixbundle` for product **LyricsGlass**.
4. In **Submission options**, justify **`runFullTrust`**: desktop tray app with GSMTC, system audio loopback, wallpaper layering, and global hotkeys; no broad file-system access declared.
5. Complete **Store listing** (product name **LyricsGlass**), **privacy policy URL**, age ratings, and screenshots.
   - Privacy policy: **<https://shiper69-afk.github.io/LyricsGlass/privacy.html>** (enable GitHub Pages: repo **Settings → Pages → Build from `main` → `/docs`**). Source: [`PRIVACY.md`](../PRIVACY.md), [`docs/privacy.html`](privacy.html).
6. Submit for certification; Microsoft re-signs the package for the Store.

---

## SignPath Foundation (not active)

A SignPath Foundation open-source application was **rejected on 2026-12-02** (public visibility / project profile requirements). **SignPath is not the current signing route** for LyricsGlass releases.

The optional **Release** workflow (`.github/workflows/release.yml`) still supports SignPath when repository secrets and variables are set. That gating is harmless and remains for a possible future reapplication; until then, GitHub releases ship **unsigned** installer and portable EXE binaries.

### SignPath GitHub configuration (if re-enrolled later)

| Name | Type | Description |
| --- | --- | --- |
| `SIGNPATH_API_TOKEN` | Secret | API token from SignPath |
| `SIGNPATH_ORGANIZATION_ID` | Variable | Organization UUID from SignPath |
| `SIGNPATH_PROJECT_SLUG` | Variable | Project slug in SignPath |
| `SIGNPATH_SIGNING_POLICY_SLUG` | Variable | Policy slug (e.g. `release-signing`) |

If all four are set, publishing a GitHub Release can submit the unsigned installer and portable EXE to SignPath before attaching assets.

---

## Code signing policy

This policy is published for transparency and for any future third-party signing program. **Store distribution does not use this policy** for the MSIX (Microsoft signs after submission).

### Scope

Only official release binaries built by the **`Release`** workflow from tagged releases on `https://github.com/shiper69-afk/LyricsGlass` would be eligible for non-Store signing when a provider is configured. Artifacts:

- `LyricsGlass_<version>_x64-setup.exe` (NSIS)
- `LyricsGlass_<version>_portable.exe` (portable)

MSIX packages are signed by Microsoft via Partner Center, not via SignPath.

### Source and build

- Source is **GPL-3.0-or-later** ([`LICENSE`](../LICENSE)), publicly hosted on GitHub.
- Release binaries are produced only on **GitHub-hosted `windows-latest` runners** from the release workflow.
- MSIX packages use the same `tauri build` / `tauri:windows:build` path as CI.

### Security

LyricsGlass does not include malware, credential theft, or security-bypass tooling. It reads public metadata via GSMTC and fetches lyrics from documented network APIs.

### Verification

- **Store**: install from Microsoft Store after publication; package is signed by Microsoft.
- **GitHub Releases**: download from [GitHub Releases](https://github.com/shiper69-afk/LyricsGlass/releases); binaries are unsigned unless SignPath (or another provider) is configured in the future.