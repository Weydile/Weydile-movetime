Unicode true
!include "MUI2.nsh"
!define MUI_ICON "MoveTime.ico"
!define MUI_UNICON "MoveTime.ico"
!include "x64.nsh"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\MoveTime"
Name "MoveTime"
OutFile "../MoveTime-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\MoveTime"
RequestExecutionLevel user
SetCompressor /SOLID lzma
VIProductVersion "0.4.0.0"
VIAddVersionKey "ProductName" "MoveTime"
VIAddVersionKey "FileDescription" "Установка MoveTime"
VIAddVersionKey "FileVersion" "0.4.0"
VIAddVersionKey "LegalCopyright" "MoveTime"

!define MUI_WELCOMEPAGE_TEXT "MoveTime будет установлен для текущего пользователя. Ярлык появится в меню «Пуск». $\r$\n$\r$\nПриложение работает без WebView2."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\MoveTime.exe"
!insertmacro MUI_PAGE_FINISH
!define MUI_UNCONFIRMPAGE_TEXT_TOP "Удалить MoveTime? Журнал разминок и настройки останутся в папке программы."
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Russian"

!macro CheckRunning
  System::Call 'kernel32::OpenMutexW(i 0x100000, i 0, w "Local\MoveTime-Desktop") p.r0'
  ${If} $0 != 0
    System::Call 'kernel32::CloseHandle(p r0)'
    MessageBox MB_OK|MB_ICONEXCLAMATION "Сначала закрой MoveTime и повтори попытку." /SD IDOK
    Abort
  ${EndIf}
!macroend
Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "Нужна 64-разрядная Windows." /SD IDOK
    Abort
  ${EndIf}
  !insertmacro CheckRunning
FunctionEnd
Function un.onInit
  !insertmacro CheckRunning
FunctionEnd

Section
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "MoveTime.exe"
  File "LICENSES.txt"
  File "README.md"
  File "movetime.sql"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\MoveTime.lnk" "$INSTDIR\MoveTime.exe"
  WriteRegStr HKCU "${KEY}" "DisplayName" "MoveTime"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "0.4.0"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\MoveTime.exe"
  WriteRegStr HKCU "${KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  ClearErrors
  Delete "$INSTDIR\MoveTime.exe"
  IfErrors 0 +3
    MessageBox MB_OK|MB_ICONSTOP "Закрой MoveTime и повтори удаление." /SD IDOK
    Abort
  Delete "$INSTDIR\LICENSES.txt"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\movetime.sql"
  Delete "$SMPROGRAMS\MoveTime.lnk"
  DeleteRegKey HKCU "${KEY}"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
