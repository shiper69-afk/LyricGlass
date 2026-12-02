//! `%LOCALAPPDATA%` data directory and legacy LyricGlass migration.

use std::fs;
use std::path::{Path, PathBuf};

pub const APP_DATA_FOLDER: &str = "LyricsGlass";
pub const LEGACY_APP_DATA_FOLDER: &str = "LyricGlass";
pub const LEGACY_EXE_NAME: &str = "lyricglass.exe";
pub const LOG_FILE_PREFIX: &str = "lyricsglass-";

pub fn local_app_data_root() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE").map(|p| {
                PathBuf::from(p)
                    .join("AppData")
                    .join("Local")
            })
        })
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn app_data_dir() -> PathBuf {
    local_app_data_root().join(APP_DATA_FOLDER)
}

pub fn legacy_app_data_dir() -> PathBuf {
    local_app_data_root().join(LEGACY_APP_DATA_FOLDER)
}

pub fn migrate_app_data_from_legacy() {
    let new_dir = app_data_dir();
    let old_dir = legacy_app_data_dir();
    if new_dir.exists() {
        return;
    }
    if !old_dir.is_dir() {
        return;
    }
    if let Err(e) = copy_dir_merge(&old_dir, &new_dir) {
        eprintln!(
            "data migration: copy {LEGACY_APP_DATA_FOLDER} -> {APP_DATA_FOLDER} failed: {e}"
        );
        return;
    }
    eprintln!(
        "data migration: copied {LEGACY_APP_DATA_FOLDER} -> {APP_DATA_FOLDER} (legacy folder kept)"
    );
}

fn copy_dir_merge(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let name = entry.file_name();
        let to = dst.join(&name);
        if file_type.is_dir() {
            copy_dir_merge(&entry.path(), &to)?;
        } else if !to.exists() {
            fs::copy(entry.path(), &to)?;
        }
    }
    Ok(())
}

#[cfg(windows)]
pub fn migrate_windows_launch_entries() {
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            crate::startup::step(&format!("launch migration: current_exe unavailable: {e}"));
            return;
        }
    };
    let exe_esc = exe.to_string_lossy().replace('\'', "''");
    let ps = format!(
        "$exe='{exe_esc}'; $run='HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Run'; \
         foreach ($name in @('LyricGlass','LyricsGlass')) {{ \
           $cur = (Get-ItemProperty -Path $run -Name $name -ErrorAction SilentlyContinue).$name; \
           if (-not $cur) {{ continue }}; \
           if ($cur -notmatch 'lyricglass\\.exe' -and $cur -notmatch 'lyricsglass\\.exe') {{ continue }}; \
           Set-ItemProperty -Path $run -Name 'LyricsGlass' -Value ('\"' + $exe + '\"'); \
           if ($name -eq 'LyricGlass') {{ Remove-ItemProperty -Path $run -Name 'LyricGlass' -ErrorAction SilentlyContinue }}; \
           exit 0 \
         }}"
    );
    if std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
    {
        crate::startup::step("launch migration: updated HKCU Run entries for lyricsglass.exe");
    }
    migrate_start_menu_shortcut_target(&exe);
}

#[cfg(windows)]
fn migrate_start_menu_shortcut_target(exe: &Path) {
    let profile = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("APPDATA").map(|p| {
                PathBuf::from(&p)
                    .parent()
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| PathBuf::from(p))
            })
        });
    let Some(profile) = profile else {
        return;
    };
    let candidates = [
        profile.join("AppData/Roaming/Microsoft/Windows/Start Menu/Programs/LyricGlass.lnk"),
        profile.join("AppData/Roaming/Microsoft/Windows/Start Menu/Programs/LyricsGlass.lnk"),
    ];
    for link in candidates {
        if !link.is_file() {
            continue;
        }
        if let Ok(out) = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                &format!(
                    "$s=(New-Object -ComObject WScript.Shell).CreateShortcut('{}'); \
                     if ($s.TargetPath -match 'lyricglass\\.exe$') {{ \
                       $s.TargetPath='{}'; $s.Save() }}",
                    link.display(),
                    exe.display()
                ),
            ])
            .output()
        {
            if out.status.success() {
                crate::startup::step(&format!(
                    "launch migration: refreshed shortcut {}",
                    link.display()
                ));
            }
        }
    }
}

#[cfg(not(windows))]
pub fn migrate_windows_launch_entries() {}