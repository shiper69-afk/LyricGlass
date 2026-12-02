; LyricsGlass NSIS hooks — process check only (no Tauri Restart Manager macro).
;
; Tauri's CheckIfAppIsRunning uses Windows Restart Manager on the main binary path.
; During uninstall this can false-positive (ERROR_MORE_DATA) when no lyricsglass.exe
; is running — e.g. the uninstaller/setup holds a transient registration on the path,
; or the product name matches the uninstaller window ("LyricsGlass"). RM shutdown then
; fails and shows "Failed to kill LyricsGlass".
;
; We instead match the exact image name lyricsglass.exe via tasklist/taskkill.

!macro LyricsGlass_EnsureMainNotRunning
  DetailPrint "LyricsGlass: checking for lyricsglass.exe / lyricglass.exe before setup..."
  nsExec::ExecToStack 'cmd /c tasklist /FI "IMAGENAME eq lyricsglass.exe" 2>nul | find /I "lyricsglass.exe"'
  Pop $0
  Pop $1
  StrCmp $1 "" lg_check_legacy
    DetailPrint "LyricsGlass: stopping lyricsglass.exe"
    ExecWait 'taskkill /F /IM lyricsglass.exe /T' $R0
  lg_check_legacy:
  nsExec::ExecToStack 'cmd /c tasklist /FI "IMAGENAME eq lyricglass.exe" 2>nul | find /I "lyricglass.exe"'
  Pop $0
  Pop $1
  StrCmp $1 "" lg_proc_done
    DetailPrint "LyricsGlass: stopping legacy lyricglass.exe"
    ExecWait 'taskkill /F /IM lyricglass.exe /T' $R0
    Sleep 500
  lg_proc_done:
    DetailPrint "LyricsGlass: main process not running (OK to continue)"
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro LyricsGlass_EnsureMainNotRunning
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro LyricsGlass_EnsureMainNotRunning
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  DetailPrint "LyricsGlass: uninstall finished"
!macroend