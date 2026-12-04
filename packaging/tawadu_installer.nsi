; Tawadu Windows Installer - NSIS script
; Built from the repo root with:
;   makensis packaging/tawadu_installer.nsi
; Requires a fresh release build (target/release/tawadu-app.exe).
; Target: Windows 10/11 (x64), per-machine install

!include "MUI2.nsh"
!include "Sections.nsh"

Name "Tawadu Setup"
OutFile "C:\Users\XBY\Projects\tawadu\artifacts\tawadu-installer.exe"
Unicode true
ShowInstDetails show
ShowUninstDetails show

; Installer version info
VIProductVersion "0.1.0.0"
VIAddVersionKey "ProductName" "Tawadu"
VIAddVersionKey "ProductVersion" "0.1.0"
VIAddVersionKey "CompanyName" "Tawadu Contributors"
VIAddVersionKey "LegalCopyright" "MIT"
VIAddVersionKey "FileVersion" "0.1.0.0"
VIAddVersionKey "FileDescription" "Tawadu prayer companion - desktop"
VIAddVersionKey "OriginalFilename" "tawadu-setup.exe"

; Install dir default
InstallDir "$PROGRAMFILES64\Tawadu"
InstallDirRegKey HKCU "Software\Tawadu" "InstallDir"

; --- Pages ---
!define MUI_WELCOME_TITLE "Tawadu Setup"
!define MUI_FINISH_TITLE "Done"
!define MUI_UNWELCOME_TITLE "Tawadu Uninstall"
!define MUI_UNFINISH_TITLE "Uninstalled"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

; License page - repo root LICENSE (MIT)
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"

; --- Sections ---
Section "Install Tawadu" SecMain
    SetOutPath "$INSTDIR"

    ; Release binary
    File "..\target\release\tawadu-app.exe"

    ; Assets (fonts, licenses, athkar, voices, cities.db)
    File /r "..\assets"

    ; Write uninstaller
    WriteUninstaller "$INSTDIR\Uninstall.exe"

    ; Shortcuts
    CreateShortcut "$SMPROGRAMS\Tawadu.lnk" "$INSTDIR\tawadu-app.exe"
    CreateShortcut "$DESKTOP\Tawadu.lnk" "$INSTDIR\tawadu-app.exe"
SectionEnd

Section "Run Tawadu after install" SecRun
    ExecWait "$INSTDIR\tawadu-app.exe"
SectionEnd

Section Uninstall
    Delete "$INSTDIR\Uninstall.exe"
    RMDir "$SMPROGRAMS\Tawadu"
    RMDir "$DESKTOP\Tawadu.lnk"
    RmDir /r "$INSTDIR"
SectionEnd

!insertmacro MUI_LANGUAGE "English"
