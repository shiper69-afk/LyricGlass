# Code signing and distribution

LyricGlass ships three Windows artifacts from GitHub Actions:

| Artifact | Purpose |
| --- | --- |
| **MSIX** (`src-tauri/target/msix/`) | Microsoft Store submission (Partner Center re-signs) |
| **NSIS installer** (`LyricGlass_*_x64-setup.exe`) | Direct download; SmartScreen-friendly when SignPath is configured |
| **Portable** (`LyricGlass_<ver>_portable.exe`) | Same binary as `lyricglass.exe`, renamed for releases |

Settings, lyrics cache, and logs use `%LOCALAPPDATA%\LyricGlass\` (not the install folder), which keeps NSIS, portable, and MSIX layouts working the same way. The MSIX manifest declares **`internetClient`** and **`runFullTrust`** (added automatically by the MSIX bundler) for GSMTC, tray, always-on-top and wallpaper windows, WASAPI loopback, global shortcuts, and bundled fonts.

---

## Code signing policy

This policy satisfies [SignPath Foundation](https://signpath.org/terms.html) expectations for open-source projects.

### Scope

Only official release binaries built by the **`Release`** workflow (`.github/workflows/release.yml`) from tagged releases on `https://github.com/shiper69-afk/LyricGlass` may be submitted for signing. Artifacts are:

- `LyricGlass_<version>_x64-setup.exe` (NSIS)
- `LyricGlass_<version>_portable.exe` (portable)

MSIX packages for the Store are uploaded to Partner Center and signed by Microsoft, not via SignPath.

### Source and build

- Source is **GPL-3.0-or-later** ([`LICENSE`](../LICENSE)), publicly hosted on GitHub.
- Release binaries are produced only on **GitHub-hosted `windows-latest` runners** from the release workflow; no manual or off-CI builds are signed.
- Signing runs only after tests and the same `tauri build` path as CI; SignPath’s GitHub connector validates workflow provenance.

### Roles

| Role | Responsibility |
| --- | --- |
| **Maintainers** | Merge PRs to `main`, create GitHub Releases from `main`, configure SignPath and Store identities, approve SignPath signing requests when required |
| **Contributors** | Open PRs; unsigned artifacts from PR builds are expected |
| **SignPath Foundation** | Issues the code-signing certificate used for GitHub release artifacts when the project is enrolled |

### What we sign

We sign **LyricGlass** executables built from this repository only. Third-party libraries (Tauri, WebView2, Rust runtime, bundled OFL fonts) remain as shipped upstream; we do not sign bundled font files separately.

### Verification

Download releases from [GitHub Releases](https://github.com/shiper69-afk/LyricGlass/releases). After SignPath is enabled, installer and portable EXEs carry an Authenticode signature from SignPath Foundation. Until secrets are configured, releases remain unsigned by design.

### Security

LyricGlass does not include malware, credential theft, or security-bypass tooling. It reads public metadata via GSMTC and fetches lyrics from documented network APIs.

---

## SignPath Foundation (GitHub releases)

### One-time enrollment

1. Confirm the project meets SignPath Foundation terms (GPL-3.0-or-later, public repo, active maintenance, documented behavior, public CI builds).
2. Apply at [SignPath Foundation](https://about.signpath.io/product/open-source) / [signpath.org](https://signpath.org).
3. Create a SignPath **project** for LyricGlass and define artifact configuration(s) for:
   - NSIS `*_setup.exe`
   - Portable `*_portable.exe`  
   (Or one ZIP artifact containing both if your policy allows.)
4. Add the **Trusted Build System** for GitHub and install the SignPath GitHub App on this repository.
5. Create a SignPath API token with **submitter** permission for the release signing policy.

### GitHub repository configuration

When enrollment is complete, add the following (unsigned builds succeed without them):

| Name | Type | Description |
| --- | --- | --- |
| `SIGNPATH_API_TOKEN` | Secret | API token from SignPath |
| `SIGNPATH_ORGANIZATION_ID` | Variable | Organization UUID from SignPath |
| `SIGNPATH_PROJECT_SLUG` | Variable | Project slug in SignPath |
| `SIGNPATH_SIGNING_POLICY_SLUG` | Variable | Policy slug (e.g. `release-signing`) |
| `SIGNPATH_ARTIFACT_CONFIGURATION_SLUG` | Variable | Optional (not wired in CI); configure a default in SignPath or extend `release.yml` |

Publishing a GitHub Release runs `.github/workflows/release.yml`. If all four required values above are set, the workflow submits the unsigned installer and portable EXE to SignPath and attaches signed copies to the release. If any are missing, the job completes and uploads **unsigned** assets only.

### Maintainer checklist after SignPath approval

1. Set secrets/variables in the GitHub repo.
2. Create a draft release tag (e.g. `v0.9.3`) from `main`.
3. Wait for the **Release** workflow; approve the SignPath request if your policy requires manual approval.
4. Publish the release and spot-check `Get-AuthenticodeSignature` on the installer.

---

## Microsoft Store (MSIX)

### One-time Partner Center setup

1. Register an **individual developer account** in [Microsoft Partner Center](https://partner.microsoft.com/dashboard) (free).
2. Reserve the app name **LyricGlass** and create a new app.
3. Open **Product identity** and copy:
   - **Package/Identity/Name**
   - **Package/Identity/Publisher** (`CN=…`)
4. Paste those values into [`src-tauri/gen/windows/bundle.config.json`](../src-tauri/gen/windows/bundle.config.json) (see also [`src-tauri/gen/windows/README.md`](../src-tauri/gen/windows/README.md)):
   - `identifier` ← Package/Identity/Name (replaces dev default `ShiperverseLabs.LyricGlass` if Partner Center assigned a different name)
   - `publisher` ← Package/Identity/Publisher (replaces dev placeholder `CN=11111111-1111-1111-1111-111111111111`)
   - `publisherDisplayName` ← `Shiperverse Labs` (must match Partner Center display name)
5. Ensure Store logo assets under `src-tauri/gen/windows/Assets/` match the Glass Orb icon (regenerate after icon changes):

   ```powershell
   npm run tauri:windows:build -- --regenerate-assets
   ```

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

1. Bump `version` in `package.json` / `tauri.conf.json` / `Cargo.toml` (MSIX version is **four parts** with the last segment `.0`, e.g. `0.9.3.0`).
2. Run CI or local MSIX build; download the MSIX artifact from the **Release** workflow or use a local build.
3. In Partner Center → **Packages**, upload the `.msix`/`.msixupload`.
4. In **Submission options**, justify **`runFullTrust`**: desktop tray app with GSMTC, system audio loopback, wallpaper layering, and global hotkeys; no broad file-system access declared.
5. Complete **Store listing**, **privacy policy URL**, age ratings, and screenshots.
   - Privacy policy: **<https://shiper69-afk.github.io/LyricGlass/privacy.html>** (after enabling GitHub Pages: repo **Settings → Pages → Build from `main` → `/docs`**). Source: [`PRIVACY.md`](../PRIVACY.md), [`docs/privacy.html`](privacy.html).
6. Submit for certification; Microsoft re-signs the package for the Store.

---

## SignPath OSS eligibility (LyricGlass)

| Requirement | Status |
| --- | --- |
| OSI-approved license (GPL-3.0-or-later) | Met ([`package.json`](../package.json), [`LICENSE`](../LICENSE)) |
| No commercial dual-licensing | Met |
| Public repository | Met |
| Actively maintained | Met |
| Already released | Met (GitHub Releases) |
| Documented functionality | Met ([`README.md`](../README.md)) |
| Verifiable public CI builds | Met (`.github/workflows/windows-build.yml`, `release.yml`) |
| Code signing policy published | Met (this file + [`README.md`](../README.md)) |
| MFA for signing team | **Maintainer action** at SignPath/GitHub enrollment |
| Privacy policy URL for Store | **Met** ([`PRIVACY.md`](../PRIVACY.md), [`docs/privacy.html`](privacy.html)); enable GitHub Pages on `/docs` for the public URL |

No gaps blocking application beyond maintainer account setup, MFA, and Store privacy policy URL.