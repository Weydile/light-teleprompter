Target amd64-unicode

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "WinVer.nsh"
!include "FileFunc.nsh"

!ifndef APP_VERSION
  !error "Pass APP_VERSION with -DAPP_VERSION=<version>"
!endif
!ifndef APP_EXE
  !error "Pass APP_EXE with -DAPP_EXE=<path to the Windows binary>"
!endif
!ifndef OUTPUT
  !define OUTPUT "LightTeleprompter-Setup-Windows-x64.exe"
!endif

!define PRODUCT "Light Teleprompter"
!define REPOSITORY "https://github.com/Weydile/light-teleprompter"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\LightTeleprompter"

Name "${PRODUCT}"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\Light Teleprompter"
InstallDirRegKey HKCU "${UNINSTALL_KEY}" "InstallLocation"
RequestExecutionLevel user
SetCompressor /SOLID lzma
BrandingText "${PRODUCT} ${APP_VERSION}"

VIProductVersion "${APP_VERSION}.0"
VIAddVersionKey "ProductName" "${PRODUCT}"
VIAddVersionKey "ProductVersion" "${APP_VERSION}"
VIAddVersionKey "FileVersion" "${APP_VERSION}.0"
VIAddVersionKey "FileDescription" "${PRODUCT} Setup"
VIAddVersionKey "CompanyName" "Weydile"
VIAddVersionKey "LegalCopyright" "Copyright Weydile"

!define MUI_ICON "../assets/icon.ico"
!define MUI_UNICON "../assets/icon.ico"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\LightTeleprompter.exe"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Russian"

LangString Unsupported ${LANG_ENGLISH} "Light Teleprompter requires Windows 10 or later on a 64-bit PC."
LangString Unsupported ${LANG_RUSSIAN} "Для Light Teleprompter требуется 64-разрядная Windows 10 или новее."
LangString DesktopShortcut ${LANG_ENGLISH} "Desktop shortcut"
LangString DesktopShortcut ${LANG_RUSSIAN} "Ярлык на рабочем столе"
LangString CopyFailed ${LANG_ENGLISH} "Could not write the application file. Close Light Teleprompter and run Setup again."
LangString CopyFailed ${LANG_RUSSIAN} "Не удалось записать файл приложения. Закройте Light Teleprompter и запустите установщик снова."
LangString RemoveFailed ${LANG_ENGLISH} "Could not remove the application file. Close Light Teleprompter and run the uninstaller again."
LangString RemoveFailed ${LANG_RUSSIAN} "Не удалось удалить файл приложения. Закройте Light Teleprompter и запустите удаление снова."

Function .onInit
  ${IfNot} ${AtLeastWin10}
    MessageBox MB_OK|MB_ICONSTOP "$(Unsupported)" /SD IDOK
    SetErrorLevel 1
    Abort
  ${EndIf}
FunctionEnd

Section "${PRODUCT}"
  SectionIn RO
  SetOutPath "$INSTDIR"
  SetOverwrite try
  ClearErrors
  File /oname=LightTeleprompter.exe "${APP_EXE}"
  IfErrors 0 copied
    MessageBox MB_OK|MB_ICONSTOP "$(CopyFailed)" /SD IDOK
    SetErrorLevel 1
    Abort
  copied:
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\Light Teleprompter.lnk" "$INSTDIR\LightTeleprompter.exe"

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${PRODUCT}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "Weydile"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\LightTeleprompter.exe"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "URLInfoAbout" "${REPOSITORY}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" $0
SectionEnd

Section /o "$(DesktopShortcut)"
  CreateShortcut "$DESKTOP\Light Teleprompter.lnk" "$INSTDIR\LightTeleprompter.exe"
SectionEnd

Section "Uninstall"
  ClearErrors
  Delete "$INSTDIR\LightTeleprompter.exe"
  IfErrors 0 removed
    MessageBox MB_OK|MB_ICONSTOP "$(RemoveFailed)" /SD IDOK
    SetErrorLevel 1
    Abort
  removed:
  Delete "$SMPROGRAMS\Light Teleprompter.lnk"
  Delete "$DESKTOP\Light Teleprompter.lnk"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
SectionEnd
