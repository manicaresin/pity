; Pitypleasure installer for Windows (64-bit). Build: makensis -DVERSION=0.1.0 pitypleasure.nsi
; Expects in this folder: pity.exe, blocklist.txt, network.ps1, COPYRIGHT.txt
Unicode true
!include "LogicLib.nsh"
!include "x64.nsh"

!ifndef VERSION
  !define VERSION "0.0.0"
!endif
!define SVC "Pitypleasure"
!define UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pitypleasure"
!define PS '"$WINDIR\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File'

Name "Pitypleasure"
OutFile "..\..\out\Pitypleasure-${VERSION}-windows-x64-setup.exe"
InstallDir "$PROGRAMFILES64\Pitypleasure"
RequestExecutionLevel admin
ShowInstDetails show
ShowUninstDetails show
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Pitypleasure"
VIAddVersionKey "FileDescription" "Pitypleasure: free porn blocker for every user and app"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "MIT License"

Page license
Page instfiles
UninstPage instfiles
LicenseText "One install protects every user and every app on this computer. Removal is possible, after a 7-day wait."
LicenseData "promise.txt"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "Pitypleasure needs 64-bit Windows 10 or 11." /SD IDOK
    Abort
  ${EndIf}
  ${DisableX64FSRedirection}
  SetRegView 64
FunctionEnd

Section "Pitypleasure"
  SetOutPath "$INSTDIR"
  ; Upgrade: a running program cannot be overwritten but can be renamed.
  ; The new one is copied beside it, then the service restarts into it.
  StrCpy $2 0
  ${If} ${FileExists} "$INSTDIR\pity.exe"
    StrCpy $2 1
    Delete "$INSTDIR\pity.old.exe"
    Rename "$INSTDIR\pity.exe" "$INSTDIR\pity.old.exe"
  ${EndIf}
  File "pity.exe"
  File "blocklist.txt"
  File "network.ps1"
  File "COPYRIGHT.txt"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  nsExec::Exec 'sc.exe create ${SVC} binPath= "\"$INSTDIR\pity.exe\" service" start= auto DisplayName= "Pitypleasure"'
  nsExec::Exec 'sc.exe config ${SVC} binPath= "\"$INSTDIR\pity.exe\" service" start= auto'
  nsExec::Exec 'sc.exe description ${SVC} "Blocks adult sites for every user and every app. Removal waits 7 days."'
  nsExec::Exec 'sc.exe failure ${SVC} reset= 86400 actions= restart/1000/restart/1000/restart/5000'
  nsExec::Exec 'sc.exe failureflag ${SVC} 1'
  ${If} $2 == 1
    nsExec::Exec 'taskkill.exe /F /FI "SERVICES eq ${SVC}"'
    Sleep 1500
  ${EndIf}
  nsExec::Exec 'sc.exe start ${SVC}'

  ; Point the system at the filter only once the filter answers, so the internet never goes dark.
  StrCpy $0 1
  ${For} $1 1 30
    nsExec::Exec '"$INSTDIR\pity.exe" status'
    Pop $0
    ${If} $0 == 0
      ${Break}
    ${EndIf}
    Sleep 500
  ${Next}
  Delete /REBOOTOK "$INSTDIR\pity.old.exe"
  ${If} $0 != 0
    MessageBox MB_OK|MB_ICONSTOP "The Pitypleasure service did not start, so nothing was changed on your network. Please try again." /SD IDOK
    Abort
  ${EndIf}
  nsExec::ExecToLog '${PS} "$INSTDIR\network.ps1" -Mode Apply -InstallDir "$INSTDIR"'

  CreateDirectory "$SMPROGRAMS\Pitypleasure"
  CreateShortcut "$SMPROGRAMS\Pitypleasure\Pitypleasure status.lnk" "$SYSDIR\cmd.exe" '/k "$INSTDIR\pity.exe" status && echo. && "$INSTDIR\pity.exe" help'

  WriteRegStr HKLM "${UNINST_KEY}" "DisplayName" "Pitypleasure"
  WriteRegStr HKLM "${UNINST_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKLM "${UNINST_KEY}" "Publisher" "Pitypleasure"
  WriteRegStr HKLM "${UNINST_KEY}" "URLInfoAbout" "https://pitypleasure.com"
  WriteRegStr HKLM "${UNINST_KEY}" "DisplayIcon" "$INSTDIR\pity.exe"
  WriteRegStr HKLM "${UNINST_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKLM "${UNINST_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKLM "${UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKLM "${UNINST_KEY}" "NoRepair" 1
SectionEnd

; The 7-day promise. Every attempt shows the words of the day, before anything is touched.
Function un.onInit
  ${DisableX64FSRedirection}
  SetRegView 64
  nsExec::ExecToStack '"$INSTDIR\pity.exe" may-remove'
  Pop $0
  Pop $1
  ${If} $0 != 0
    MessageBox MB_OK|MB_ICONINFORMATION "$1$\r$\nNothing was removed." /SD IDOK
    SetErrorLevel 1
    Quit
  ${EndIf}
  MessageBox MB_OK|MB_ICONINFORMATION "$1" /SD IDOK
FunctionEnd

Section "Uninstall"
  nsExec::Exec 'sc.exe stop ${SVC}'
  Sleep 2000
  nsExec::ExecToLog '${PS} "$INSTDIR\network.ps1" -Mode Restore -InstallDir "$INSTDIR"'
  nsExec::Exec 'sc.exe delete ${SVC}'
  nsExec::Exec 'taskkill.exe /F /IM pity.exe'
  Sleep 500
  Delete "$INSTDIR\pity.exe"
  Delete "$INSTDIR\pity.old.exe"
  Delete "$INSTDIR\blocklist.txt"
  Delete "$INSTDIR\network.ps1"
  Delete "$INSTDIR\COPYRIGHT.txt"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  RMDir /r "$SMPROGRAMS\Pitypleasure"
  RMDir /r "$COMMONPROGRAMDATA\Pitypleasure"
  DeleteRegKey HKLM "${UNINST_KEY}"
SectionEnd
