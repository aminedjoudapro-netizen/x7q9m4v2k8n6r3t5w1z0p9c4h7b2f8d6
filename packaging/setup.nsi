Unicode true
RequestExecutionLevel user
!include "LogicLib.nsh"
!include "FileFunc.nsh"
Name "SystemWorks"
OutFile "..\dist\SystemWorks-Setup-x64.exe"
InstallDir "$LOCALAPPDATA\Programs\SystemWorks"
Icon "..\icons\icon.ico"
SetCompressor /SOLID lzma
Page instfiles
UninstPage uninstConfirm
UninstPage instfiles

!macro CheckLocation PREFIX
Function ${PREFIX}CheckLocation
  ; Reject redirected installation paths and any reparse point on the ancestry.
  StrCmp "$INSTDIR" "$LOCALAPPDATA\Programs\SystemWorks" 0 rejected
  UserInfo::GetAccountType
  Pop $0
  StrCmp $0 "Admin" rejected
  StrCpy $1 "$INSTDIR"
  loop:
    System::Call 'kernel32::GetFileAttributesW(w r1)i.r0'
    IntCmp $0 -1 parent
    IntOp $0 $0 & 0x400
    IntCmp $0 0 parent rejected rejected
  parent:
    ${GetParent} "$1" $2
    StrCmp $2 "" accepted
    StrCmp $2 $1 accepted
    StrCpy $1 "$2"
    Goto loop
  rejected:
    SetErrorLevel 2
    Abort "Invalid installation directory or elevated context."
  accepted:
FunctionEnd
!macroend
!insertmacro CheckLocation ""
!insertmacro CheckLocation "un."

Section
  SetShellVarContext current
  Call CheckLocation
  IfFileExists "$SMPROGRAMS\SystemWorks.lnk" conflict
  ReadRegStr $1 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\SystemWorks" "DisplayName"
  StrCmp $1 "" +2
  Goto conflict
  ; CreateDirectoryW atomically asserts the leaf did not already exist.
  CreateDirectory "$LOCALAPPDATA\Programs"
  System::Call 'kernel32::CreateDirectoryW(w "$INSTDIR",p 0)i.r0'
  StrCmp $0 0 conflict
  Call CheckLocation
  ClearErrors
  SetOutPath "$INSTDIR"
  File "..\target\release\SystemWorks.exe"
  File "..\target\release\sw-report.exe"
  File "..\THIRD_PARTY_NOTICES.md"
  File "..\THIRD_PARTY_LICENSES.zip"
  File "..\docs\SBOM.cdx.json"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  IfErrors failed
  ClearErrors
  FileOpen $0 "$INSTDIR\systemworks.install" w
  FileWrite $0 "SystemWorks-0.1.0-x64"
  FileClose $0
  CreateShortcut "$SMPROGRAMS\SystemWorks.lnk" "$INSTDIR\SystemWorks.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\SystemWorks" "DisplayName" "SystemWorks"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\SystemWorks" "DisplayVersion" "0.1.0"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\SystemWorks" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  IfErrors failed
  Goto done
  conflict:
    SetErrorLevel 3
    Abort "An installation or conflicting path already exists. Remove the previous installation first."
  failed:
    SetErrorLevel 4
    Abort "Installation failed. Inspect the installation directory."
  done:
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  Call un.CheckLocation
  ClearErrors
  FileOpen $0 "$INSTDIR\systemworks.install" r
  FileRead $0 $1
  FileClose $0
  StrCmp $1 "SystemWorks-0.1.0-x64" +3
  SetErrorLevel 3
  Abort "Installation marker missing or unrecognized."
  ClearErrors
  Delete "$INSTDIR\sw-report.exe"
  Delete "$INSTDIR\SystemWorks.exe"
  Delete "$INSTDIR\THIRD_PARTY_NOTICES.md"
  Delete "$INSTDIR\THIRD_PARTY_LICENSES.zip"
  Delete "$INSTDIR\SBOM.cdx.json"
  IfErrors failed
  ReadRegStr $1 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "SystemWorksBackground"
  StrCmp $1 '$"$INSTDIR\SystemWorks.exe$" --monitor-at-login' 0 +4
  ClearErrors
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "SystemWorksBackground"
  IfErrors failed
  Delete "$SMPROGRAMS\SystemWorks.lnk"
  Delete "$INSTDIR\Uninstall.exe"
  IfErrors failed
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\SystemWorks"
  Delete "$INSTDIR\systemworks.install"
  RMDir "$INSTDIR"
  Goto done
  failed:
    SetErrorLevel 4
    Abort "Removal incomplete. Close SystemWorks and retry."
  done:
SectionEnd
