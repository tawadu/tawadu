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

!ifndef APP_VERSION
  !define APP_VERSION "0.1.0"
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
VIAddVersionKey "CompanyName" "Tawadu Contributors"
VIAddVersionKey "LegalCopyright" "MIT"
VIAddVersionKey "FileDescription" "Tawadu prayer companion - desktop"
VIAddVersionKey "OriginalFilename" "tawadu-setup.exe"

; Per-user install dir (no admin/UAC). city_db_path() looks beside the exe.
InstallDir "$LOCALAPPDATA\Programs\Tawadu"
InstallDirRegKey HKCU "Software\Tawadu" "InstallDir"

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
  SetOutPath "$INSTDIR"

  ; Release binary (fonts/voices/athkar are embedded inside it)
  File "..\target\release\tawadu-app.exe"

  ; The only runtime asset the app reads from disk: the city index.
  File "..\assets\cities.db"

  ; Licences + MIT license for the About/legal page.
  File /r "..\assets\licenses"
  File "..\LICENSE"

  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateShortcut "$SMPROGRAMS\Tawadu.lnk" "$INSTDIR\tawadu-app.exe"
  CreateShortcut "$DESKTOP\Tawadu.lnk" "$INSTDIR\tawadu-app.exe"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\Uninstall.exe"
  Delete "$SMPROGRAMS\Tawadu.lnk"
  Delete "$DESKTOP\Tawadu.lnk"
  RMDir "$SMPROGRAMS"
  RMDir "$DESKTOP"
  RmDir /r "$INSTDIR"
SectionEnd

!insertmacro MUI_LANGUAGE "English"