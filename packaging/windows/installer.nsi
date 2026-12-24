Unicode True

!ifndef ROOT_DIR
  !define ROOT_DIR "..\.."
!endif
!ifndef VERSION
  !searchparse /FILE "${ROOT_DIR}\Cargo.toml" 'version = "' VERSION '"'
!endif
!ifndef VI_VERSION
  !define VI_VERSION "${VERSION}.0"
!endif
!ifndef ARCH_LABEL
  !define ARCH_LABEL "x64"
!endif
!ifndef EXE_PATH
  !define EXE_PATH "${ROOT_DIR}\target\x86_64-pc-windows-msvc\release\pathfinder.exe"
!endif
!ifndef OUT_FILE
  !define OUT_FILE "${ROOT_DIR}\dist\pathfinder-${VERSION}-windows-${ARCH_LABEL}-setup.exe"
!endif

!define APP_NAME "Pathfinder"
!define APP_PUBLISHER "Baris Kisir"
!define APP_URL "https://github.com/bariskisir/pathfinder"
!define APP_EXE "pathfinder.exe"
!define INSTALL_REG "Software\Pathfinder"
!define UNINSTALL_REG "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pathfinder"

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"
!include "Sections.nsh"

Name "${APP_NAME}"
OutFile "${OUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\${APP_NAME}"
InstallDirRegKey HKCU "${INSTALL_REG}" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
BrandingText "${APP_NAME} ${VERSION}"

VIProductVersion "${VI_VERSION}"
VIAddVersionKey "ProductName" "${APP_NAME}"
VIAddVersionKey "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey "FileDescription" "${APP_NAME} Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT License - Baris Kisir"

!define MUI_ICON "${ROOT_DIR}\build\icon.ico"
!define MUI_UNICON "${ROOT_DIR}\build\icon.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${APP_NAME}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${ROOT_DIR}\LICENSE"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "${APP_NAME} (Required)" SecCore
  SectionIn RO
  SetShellVarContext current
  SetOutPath "$INSTDIR"

  ; Gracefully close any running Pathfinder instance so pathfinder.exe can be updated cleanly.
  nsExec::Exec 'taskkill /IM "${APP_EXE}"'
  Pop $0
  ${If} $0 == 0
    Sleep 800
  ${EndIf}
  nsExec::Exec 'taskkill /F /IM "${APP_EXE}"'
  Pop $0
  ${If} $0 == 0
    Sleep 500
  ${EndIf}

  File "${EXE_PATH}"
  File "${ROOT_DIR}\build\icon.png"
  File "${ROOT_DIR}\build\icon.ico"
  File "${ROOT_DIR}\LICENSE"
  File "${ROOT_DIR}\README.md"

  SetOutPath "$INSTDIR\locales"
  File "${ROOT_DIR}\locales\*.json"
  SetOutPath "$INSTDIR"

  WriteRegStr HKCU "${INSTALL_REG}" "InstallDir" "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\icon.ico" 0
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\icon.ico" 0

  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0

  WriteRegStr HKCU "${UNINSTALL_REG}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_REG}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_REG}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_REG}" "URLInfoAbout" "${APP_URL}"
  WriteRegStr HKCU "${UNINSTALL_REG}" "DisplayIcon" "$INSTDIR\icon.ico"
  WriteRegStr HKCU "${UNINSTALL_REG}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_REG}" "InstallLocation" "$INSTDIR"
  WriteRegDWORD HKCU "${UNINSTALL_REG}" "EstimatedSize" "$0"
  WriteRegDWORD HKCU "${UNINSTALL_REG}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_REG}" "NoRepair" 1
SectionEnd

Section "Desktop Shortcut" SecDesktop
  SetShellVarContext current
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\icon.ico" 0
SectionEnd

Function .onInit
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/UPDATE" $1
  ${IfNot} ${Errors}
    !insertmacro UnselectSection ${SecDesktop}
    SectionSetFlags ${SecDesktop} ${SF_RO}
  ${ElseIf} ${FileExists} "$INSTDIR\${APP_EXE}"
    !insertmacro UnselectSection ${SecDesktop}
  ${EndIf}
FunctionEnd

LangString DESC_SecCore ${LANG_ENGLISH} "Install ${APP_NAME} application files and translations."
LangString DESC_SecDesktop ${LANG_ENGLISH} "Create a ${APP_NAME} shortcut on your Desktop."

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecCore} $(DESC_SecCore)
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} $(DESC_SecDesktop)
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  SetShellVarContext current

  nsExec::Exec 'taskkill /IM "${APP_EXE}"'
  Pop $0
  ${If} $0 == 0
    Sleep 600
  ${EndIf}
  nsExec::Exec 'taskkill /F /IM "${APP_EXE}"'
  Pop $0
  ${If} $0 == 0
    Sleep 400
  ${EndIf}

  Delete "$DESKTOP\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk"
  RMDir "$SMPROGRAMS\${APP_NAME}"

  Delete "$INSTDIR\${APP_EXE}"
  Delete "$INSTDIR\${APP_EXE}.old"
  Delete "$INSTDIR\icon.png"
  Delete "$INSTDIR\icon.ico"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir /r "$INSTDIR\locales"
  RMDir "$INSTDIR"

  DeleteRegKey HKCU "${UNINSTALL_REG}"
  DeleteRegKey HKCU "${INSTALL_REG}"
SectionEnd
