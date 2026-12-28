; Tawadu Windows Installer — NSIS 3.x (MUI2)
;
; Build from the repo root:
;   makensis /DAPP_VERSION=<ver> /DOUTFILE="<abs path>\tawadu-<ver>-windows-x64-setup.exe" packaging\tawadu_installer.nsi
; or via packaging\build_windows.ps1 (which handles version + output + the portable zip).
;
; Runtime assets (verified): the app embeds fonts, athkar corpus and the starter
; voice packs. The ONLY external file it needs is assets/cities.db (resolved
; beside the exe by city_db_path in main.rs). Licences ship for the About/legal
; page. So the installer ships: exe + cities.db + assets/licenses + LICENSE.
;
; Per-user install (no UAC) to %LOCALAPPDATA%\Programs\Tawadu. Windows 10/11 x64.

!include "MUI2.nsh"
!include "FileFunc.nsh"

; The version MUST come from the build (/DAPP_VERSION=<x.y.z>, read from
; `cargo metadata` by packaging\build_windows.ps1). A silent fallback used to
; stamp a stale version into the file properties and the uninstall entry —
; fail loudly instead of shipping a mislabelled installer.
!ifndef APP_VERSION
  !error "APP_VERSION is not defined. Build via packaging\build_windows.ps1 or pass /DAPP_VERSION=<x.y.z> to makensis."
!endif
!ifndef OUTFILE
  !define OUTFILE "dist\tawadu-${APP_VERSION}-windows-x64-setup.exe"
!endif

Name "Tawadu"
OutFile "${OUTFILE}"
RequestExecutionLevel user
Unicode true
SetCompressor /SOLID lzma
ShowInstDetails show
ShowUninstDetails show

VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey "ProductName" "Tawadu"
VIAddVersionKey "ProductVersion" "${APP_VERSION}"
VIAddVersionKey "FileVersion" "${APP_VERSION}"
VIAddVersionKey "CompanyName" "Tawadu Contributors"
VIAddVersionKey "LegalCopyright" "MIT"
VIAddVersionKey "FileDescription" "Tawadu prayer companion - desktop"
VIAddVersionKey "OriginalFilename" "tawadu-setup.exe"

; Per-user install dir (no admin/UAC). city_db_path() looks beside the exe.
InstallDir "$LOCALAPPDATA\Programs\Tawadu"
InstallDirRegKey HKCU "Software\Tawadu" "InstallDir"

; Add/Remove Programs entry (per-user, HKCU — no elevation needed).
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Tawadu"

!define MUI_WELCOME_TITLE "Tawadu Setup"
!define MUI_FINISH_TITLE "Done"
!define MUI_UNWELCOME_TITLE "Tawadu Uninstall"
!define MUI_UNFINISH_TITLE "Uninstalled"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISH_RUN "$INSTDIR\tawadu-app.exe"
!define MUI_FINISH_RUN_TEXT "Launch Tawadu"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

Section "Install Tawadu" SecMain
  ; Per-user shell folders ($SMPROGRAMS / $DESKTOP resolve to the current user).
  SetShellVarContext current
  SetOutPath "$INSTDIR"

  ; Release binary (fonts/voices/athkar are embedded inside it)
  File "..\target\release\tawadu-app.exe"

  ; The only runtime asset the app reads from disk: the city index.
  File "..\assets\cities.db"

  ; Licences + MIT license for the About/legal page.
  ; NOTE: plain `File /r "..\assets\licenses"` makes NSIS recurse from
  ; `..\assets` and pick up every subdirectory named `licenses` at any depth
  ; (it also swept assets\voices\starter-*\licenses\ into the installer).
  ; The licences folder is flat, so copy its files explicitly instead.
  SetOutPath "$INSTDIR\licenses"
  File "..\assets\licenses\*.*"
  SetOutPath "$INSTDIR"
  File "..\LICENSE"

  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ; Remember where we installed (InstallDirRegKey reads this on upgrade; the
  ; uninstaller clears it).
  WriteRegStr HKCU "Software\Tawadu" "InstallDir" "$INSTDIR"

  ; Add/Remove Programs entry so Tawadu shows up in Settings > Apps.
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2   ; $0 = installed size in KiB
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "Tawadu"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "Tawadu Contributors"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\tawadu-app.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" $0
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1

  CreateShortcut "$SMPROGRAMS\Tawadu.lnk" "$INSTDIR\tawadu-app.exe"
  CreateShortcut "$DESKTOP\Tawadu.lnk" "$INSTDIR\tawadu-app.exe"
SectionEnd

Section "Uninstall"
  SetShellVarContext current

  ; Registry first: drop the Add/Remove Programs entry and the install-dir hint.
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegValue HKCU "Software\Tawadu" "InstallDir"
  DeleteRegKey /ifempty HKCU "Software\Tawadu"

  Delete "$SMPROGRAMS\Tawadu.lnk"
  Delete "$DESKTOP\Tawadu.lnk"
  RMDir "$SMPROGRAMS"
  RMDir "$DESKTOP"

  ; Safety: only wipe $INSTDIR recursively when it really is a Tawadu install
  ; directory (last path segment "\Tawadu"). A stale or hand-edited InstallDir
  ; — e.g. C:\, a drive root or the user profile — must never be nuked. In
  ; that case only our own files are removed and the directory is left alone.
  StrCpy $0 "$INSTDIR" 7 -7
  StrCmp $0 "\Tawadu" 0 tawadu_not_ours

    Delete "$INSTDIR\Uninstall.exe"
    RmDir /r "$INSTDIR"
    Goto tawadu_uninstall_done

  tawadu_not_ours:
    Delete "$INSTDIR\tawadu-app.exe"
    Delete "$INSTDIR\cities.db"
    Delete "$INSTDIR\LICENSE"
    Delete "$INSTDIR\Uninstall.exe"
    RmDir /r "$INSTDIR\licenses"
    RMDir "$INSTDIR"   ; only succeeds if empty

  tawadu_uninstall_done:
SectionEnd

!insertmacro MUI_LANGUAGE "English"
