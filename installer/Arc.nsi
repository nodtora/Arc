; Установщик Arc (NSIS 3, Unicode). Сборка: makensis Arc.nsi
; Параметры: -DARC_EXE=путь\к\Arc.exe  -DVERSION=10.6.2  -DOUT=имя.exe
Unicode true

!define APP "Arc"
!ifndef VERSION
  !define VERSION "10.6.2"
!endif
!ifndef ARC_EXE
  !define ARC_EXE "..\target\x86_64-pc-windows-gnu\release\Arc.exe"
!endif
!ifndef ARC_MCP
  !define ARC_MCP "..\target\x86_64-pc-windows-gnu\release\arc-mcp.exe"
!endif
!ifndef OUT
  !define OUT "Arc-Setup-${VERSION}.exe"
!endif
!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP}"

Name "${APP}"
OutFile "${OUT}"
; Arc хранит данные рядом с Arc.exe, поэтому ставим в профиль пользователя:
; в Program Files обычный пользователь не смог бы сохранять карты.
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\${APP}"
InstallDirRegKey HKCU "Software\${APP}" "InstallDir"
SetCompressor /SOLID lzma
BrandingText "${APP} ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "${APP}"
VIAddVersionKey "FileDescription" "${APP} Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "${APP}"

!include MUI2.nsh
!include LogicLib.nsh
!include FileFunc.nsh
!insertmacro GetSize

!define MUI_ICON "..\Arc.ico"
!define MUI_UNICON "..\Arc.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_TEXT "$(RUN_TEXT)"
!define MUI_FINISHPAGE_RUN_FUNCTION LaunchArc

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; Язык выбирается автоматически по языку системы, запасной вариант — первый в списке.
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Russian"

LangString NAME_MAIN ${LANG_ENGLISH} "Arc (required)"
LangString NAME_MAIN ${LANG_RUSSIAN} "Arc (обязательно)"
LangString NAME_START ${LANG_ENGLISH} "Start menu shortcut"
LangString NAME_START ${LANG_RUSSIAN} "В меню «Пуск»"
LangString NAME_DESK ${LANG_ENGLISH} "Desktop shortcut"
LangString NAME_DESK ${LANG_RUSSIAN} "На рабочий стол"
LangString DESC_MAIN ${LANG_ENGLISH} "Arc program files, README and licenses."
LangString DESC_MAIN ${LANG_RUSSIAN} "Программа Arc, инструкция и лицензии."
LangString DESC_START ${LANG_ENGLISH} "Add Arc to the Start menu."
LangString DESC_START ${LANG_RUSSIAN} "Добавить Arc в меню «Пуск»."
LangString DESC_DESK ${LANG_ENGLISH} "Add an Arc shortcut to the desktop."
LangString DESC_DESK ${LANG_RUSSIAN} "Добавить ярлык Arc на рабочий стол."
LangString RUN_TEXT ${LANG_ENGLISH} "Run Arc"
LangString RUN_TEXT ${LANG_RUSSIAN} "Запустить Arc"

Function LaunchArc
  SetOutPath "$INSTDIR"
  Exec '"$INSTDIR\Arc.exe"'
FunctionEnd

Section "$(NAME_MAIN)" SecMain
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "${ARC_EXE}"
  File "${ARC_MCP}"
  File "..\Arc.ico"
  File "..\README.txt"
  File "..\ThirdParty.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\${APP}" "InstallDir" "$INSTDIR"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayName" "${APP}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINST_KEY}" "Publisher" "${APP}"
  WriteRegStr HKCU "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\Arc.exe"
  WriteRegStr HKCU "${UNINST_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINST_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINST_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINST_KEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${UNINST_KEY}" "EstimatedSize" "$0"
SectionEnd

Section "$(NAME_START)" SecStart
  SetOutPath "$INSTDIR"
  CreateShortcut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\Arc.exe" "" "$INSTDIR\Arc.exe" 0
SectionEnd

Section /o "$(NAME_DESK)" SecDesk
  SetOutPath "$INSTDIR"
  CreateShortcut "$DESKTOP\${APP}.lnk" "$INSTDIR\Arc.exe" "" "$INSTDIR\Arc.exe" 0
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecMain} "$(DESC_MAIN)"
  !insertmacro MUI_DESCRIPTION_TEXT ${SecStart} "$(DESC_START)"
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesk} "$(DESC_DESK)"
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  Delete "$INSTDIR\Arc.exe"
  Delete "$INSTDIR\arc-mcp.exe"
  Delete "$INSTDIR\Arc.ico"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\ThirdParty.txt"
  Delete "$SMPROGRAMS\${APP}.lnk"
  Delete "$DESKTOP\${APP}.lnk"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINST_KEY}"
  DeleteRegKey HKCU "Software\${APP}"
SectionEnd
