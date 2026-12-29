!include "MUI2.nsh"

!ifndef WIN_DIR
  !define WIN_DIR "../../target/dist-win"
!endif
!ifndef DIST_DIR
  !define DIST_DIR "../../target/dist"
!endif

Name "Folio 0.1.6"
OutFile "${DIST_DIR}/Folio-Setup-x86_64.exe"
InstallDir "$PROGRAMFILES64\Folio"
InstallDirRegKey HKLM "Software\Folio" "Install_Dir"
RequestExecutionLevel admin
Unicode True
SetCompressor /SOLID lzma

!define MUI_ABORTWARNING
!define MUI_ICON "../icons/folio.ico"
!define MUI_UNICON "../icons/folio.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\folio.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch Folio"

; Standard Windows installation wizard pages
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

; Uninstaller pages
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "Folio Media Player (Required)" SecCore
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "${WIN_DIR}/folio.exe"
  File "${WIN_DIR}/libmpv-2.dll"

  WriteRegStr HKLM "Software\Folio" "Install_Dir" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "DisplayName" "Folio"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "DisplayVersion" "0.1.6"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "Publisher" "Folio"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "NoRepair" 1

  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\Folio"
  CreateShortcut "$SMPROGRAMS\Folio\Folio.lnk" "$INSTDIR\folio.exe"
  CreateShortcut "$SMPROGRAMS\Folio\Uninstall Folio.lnk" "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Desktop Shortcut" SecDesktop
  CreateShortcut "$DESKTOP\Folio.lnk" "$INSTDIR\folio.exe"
SectionEnd

LangString DESC_SecCore ${LANG_ENGLISH} "Installs Folio (folio.exe) and libmpv-2.dll."
LangString DESC_SecDesktop ${LANG_ENGLISH} "Creates a Folio shortcut on the Desktop."

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecCore} $(DESC_SecCore)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} $(DESC_SecDesktop)
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  Delete "$DESKTOP\Folio.lnk"
  Delete "$SMPROGRAMS\Folio\Folio.lnk"
  Delete "$SMPROGRAMS\Folio\Uninstall Folio.lnk"
  RMDir "$SMPROGRAMS\Folio"

  Delete "$INSTDIR\folio.exe"
  Delete "$INSTDIR\libmpv-2.dll"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio"
  DeleteRegKey HKLM "Software\Folio"
SectionEnd
