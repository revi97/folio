!include "MUI2.nsh"

!ifndef FOLIO_EXE
  !define FOLIO_EXE "../../target/dist-win/folio.exe"
!endif
!ifndef LIBMPV_DLL
  !define LIBMPV_DLL "../../target/dist-win/libmpv-2.dll"
!endif
!ifndef ICON_FILE
  !define ICON_FILE "../icons/folio.ico"
!endif
!ifndef OUT_FILE
  !define OUT_FILE "../../target/dist/Folio-Setup-x86_64.exe"
!endif

Name "Folio 0.1.11"
OutFile "${OUT_FILE}"
InstallDir "$PROGRAMFILES64\Folio"
InstallDirRegKey HKLM "Software\Folio" "Install_Dir"
RequestExecutionLevel admin
Unicode True
SetCompressor /SOLID lzma

!define MUI_ABORTWARNING
!define MUI_ICON "${ICON_FILE}"
!define MUI_UNICON "${ICON_FILE}"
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
  SetShellVarContext all
  SetOutPath "$INSTDIR"
  File "${FOLIO_EXE}"
  File "${LIBMPV_DLL}"
  File "${ICON_FILE}"

  WriteRegStr HKLM "Software\Folio" "Install_Dir" "$INSTDIR"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "DisplayName" "Folio"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "DisplayVersion" "0.1.11"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "Publisher" "Folio"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "DisplayIcon" "$INSTDIR\folio.ico"
  WriteRegStr HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "NoModify" 1
  WriteRegDWORD HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio" "NoRepair" 1

  WriteUninstaller "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Start Menu Shortcut" SecStartMenu
  SetShellVarContext all
  CreateDirectory "$SMPROGRAMS\Folio"
  CreateShortcut "$SMPROGRAMS\Folio\Folio.lnk" "$INSTDIR\folio.exe" "" "$INSTDIR\folio.ico" 0
  CreateShortcut "$SMPROGRAMS\Folio\Uninstall Folio.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\folio.ico" 0
SectionEnd

Section "Desktop Shortcut" SecDesktop
  SetShellVarContext all
  CreateShortcut "$DESKTOP\Folio.lnk" "$INSTDIR\folio.exe" "" "$INSTDIR\folio.ico" 0
SectionEnd

LangString DESC_SecCore ${LANG_ENGLISH} "Installs Folio (folio.exe) and libmpv-2.dll."
LangString DESC_SecStartMenu ${LANG_ENGLISH} "Adds Folio and Uninstall shortcuts to the Start Menu."
LangString DESC_SecDesktop ${LANG_ENGLISH} "Creates a Folio shortcut on the Desktop."

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecCore} $(DESC_SecCore)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecStartMenu} $(DESC_SecStartMenu)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} $(DESC_SecDesktop)
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  SetShellVarContext all
  Delete "$DESKTOP\Folio.lnk"
  Delete "$SMPROGRAMS\Folio\Folio.lnk"
  Delete "$SMPROGRAMS\Folio\Uninstall Folio.lnk"
  RMDir "$SMPROGRAMS\Folio"

  Delete "$INSTDIR\folio.exe"
  Delete "$INSTDIR\libmpv-2.dll"
  Delete "$INSTDIR\folio.ico"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  DeleteRegKey HKLM "Software\Microsoft\Windows\CurrentVersion\Uninstall\Folio"
  DeleteRegKey HKLM "Software\Folio"
SectionEnd
