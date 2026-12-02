# Code signing and distribution

LyricGlass ships three Windows artifacts from GitHub Actions:

| Artifact | Purpose |
| --- | --- |
| **MSIX** (`src-tauri/target/msix/`) | Microsoft Store submission (Partner Center re-signs) |
| **NSIS installer** (`LyricGlass_*_x64-setup.exe`) | Direct download (unsigned from CI/releases unless a signing provider is configured later) |
| **Portable** (`LyricGlass_<ver>_portable.exe`) | Same binary as `lyricglass.exe`, renamed for releases |

Settings, lyrics cache, and logs use `%LOCALAPPDATA%\LyricGlass\` (not the install folder), which keeps NSIS, portable, and MSIX layouts working the same way. The MSIX manifest declares **`internetClient`** and **`runFullTrust`** (added automatically by the MSIX bundler) for GSMTC, tray, always-on-top and wallpaper windows, WASAPI loopback, global shortcuts, and bundled fonts.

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

The executable remains `lyricglass.exe` and the in-app product name stays **LyricGlass**; only MSIX / Store customer-facing metadata uses **LyricsGlass**.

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
   - Privacy policy: **<https://shiper69-afk.github.io/LyricGlass/privacy.html>** (enable GitHub Pages: repo **Settings → Pages → Build from `main` → `/docs`**). Source: [`PRIVACY.md`](../PRIVACY.md), [`docs/privacy.html`](privacy.html).
6. Submit for certification; Microsoft re-signs the package for the Store.

---

## SignPath Foundation (not active)

A SignPath Foundation open-source application was **rejected on 2026-12-02** (public visibility / project profile requirements). **SignPath is not the current signing route** for LyricGlass releases.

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

Only official release binaries built by the **`Release`** workflow from tagged releases on `https://github.com/shiper69-afk/LyricGlass` would be eligible for non-Store signing when a provider is configured. Artifacts:

- `LyricGlass_<version>_x64-setup.exe` (NSIS)
- `LyricGlass_<version>_portable.exe` (portable)

MSIX packages are signed by Microsoft via Partner Center, not via SignPath.

### Source and build

- Source is **GPL-3.0-or-later** ([`LICENSE`](../LICENSE)), publicly hosted on GitHub.
- Release binaries are produced only on **GitHub-hosted `windows-latest` runners** from the release workflow.
- MSIX packages use the same `tauri build` / `tauri:windows:build` path as CI.

### Security

LyricGlass does not include malware, credential theft, or security-bypass tooling. It reads public metadata via GSMTC and fetches lyrics from documented network APIs.

### Verification

- **Store**: install from Microsoft Store after publication; package is signed by Microsoft.
- **GitHub Releases**: download from [GitHub Releases](https://github.com/shiper69-afk/LyricGlass/releases); binaries are unsigned unless SignPath (or another provider) is configured in the future.