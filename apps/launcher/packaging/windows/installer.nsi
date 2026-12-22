; The rustcraft launcher's installer for Windows, `rustcraft-launcher-windows-x86_64-setup.exe`.
; Built by archives.yml on Linux with NSIS 3 (Ubuntu's `nsis`), from the launcher built for Windows:
;
;     makensis -DVERSION=0.3 -DEXE=/abs/rustcraft-launcher.exe -DOUTFILE=/abs/setup.exe installer.nsi
;
; It installs for the user alone, without administrator rights, in
; %LOCALAPPDATA%\Programs\rustcraft launcher: a folder the user can write, where the launcher
; replaces its own exe when it updates itself (apps/launcher/README.md). The installer is not used for the
; updates, so the version shown in Installed apps is the one installed by it. The uninstaller removes
; the exe and the shortcuts and leaves the launcher's data (%APPDATA%\rustcraft-launcher) and the
; game's (%APPDATA%\rustcraft), and says so. Unsigned: SmartScreen warns about it.

Unicode true
ManifestDPIAware true
RequestExecutionLevel user
SetCompressor /SOLID lzma

!ifndef VERSION | EXE | OUTFILE
  !error "Give -DVERSION=0.N -DEXE=<the launcher's exe> -DOUTFILE=<the installer to write>"
!endif

!define NAME "rustcraft launcher"
!define PUBLISHER "rustcraft"
!define WEBSITE "https://rustcraft.dev"
!define EXE_NAME "rustcraft-launcher.exe"
!define ICON_NAME "rustcraft-launcher.ico"
!define FONT_LICENSE_NAME "rustcraft-cjk-OFL.txt"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\rustcraft-launcher"

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"

Name "${NAME}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\Programs\${NAME}"
BrandingText "${NAME} v${VERSION}"
ShowInstDetails nevershow
ShowUninstDetails nevershow

VIProductVersion "${VERSION}.0.0"
VIAddVersionKey /LANG=0 "ProductName" "${NAME}"
VIAddVersionKey /LANG=0 "ProductVersion" "${VERSION}"
VIAddVersionKey /LANG=0 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=0 "FileDescription" "${NAME} setup"
VIAddVersionKey /LANG=0 "CompanyName" "${PUBLISHER}"
VIAddVersionKey /LANG=0 "LegalCopyright" "MIT License"

!define MUI_ICON "${ICON_NAME}"
!define MUI_UNICON "${ICON_NAME}"
!define MUI_ABORTWARNING
!define MUI_COMPONENTSPAGE_NODESC

!define MUI_PAGE_CUSTOMFUNCTION_LEAVE ComponentsLeave
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXE_NAME}"
!define MUI_FINISHPAGE_RUN_TEXT "$(RunLauncher)"
!insertmacro MUI_PAGE_FINISH

!define MUI_UNCONFIRMPAGE_TEXT_TOP "$(DataKept)"
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; The first is the default; a system in French gets French
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "French"

LangString DesktopShortcut ${LANG_ENGLISH} "Desktop shortcut"
LangString DesktopShortcut ${LANG_FRENCH} "Raccourci sur le bureau"
LangString RunLauncher ${LANG_ENGLISH} "Start ${NAME}"
LangString RunLauncher ${LANG_FRENCH} "Lancer ${NAME}"
LangString LauncherOpen ${LANG_ENGLISH} "${NAME} is open. Close it to go on?"
LangString LauncherOpen ${LANG_FRENCH} "${NAME} est ouvert. Le fermer pour continuer ?"
LangString LauncherStillOpen ${LANG_ENGLISH} "${NAME} is still open. Close it, then retry."
LangString LauncherStillOpen ${LANG_FRENCH} "${NAME} est encore ouvert. Fermez-le, puis réessayez."
LangString DataKept ${LANG_ENGLISH} "${NAME} and its shortcuts will be removed. Your worlds, settings and installed versions of the game stay in $APPDATA\rustcraft-launcher and $APPDATA\rustcraft: delete those folders yourself to remove them too."
LangString DataKept ${LANG_FRENCH} "${NAME} et ses raccourcis vont être supprimés. Vos mondes, réglages et versions du jeu installées restent dans $APPDATA\rustcraft-launcher et $APPDATA\rustcraft : supprimez vous-même ces dossiers pour les effacer aussi."

; Whether the launcher's exe is free: a running exe cannot be opened for writing. Leaves 1 (free)
; or 0 on the stack. Defined for the installer and the uninstaller, as NSIS wants.
!macro EXE_FREE un
  Function ${un}ExeFree
    ${IfNot} ${FileExists} "$INSTDIR\${EXE_NAME}"
      Push 1
      Return
    ${EndIf}
    ClearErrors
    FileOpen $0 "$INSTDIR\${EXE_NAME}" a
    ${If} ${Errors}
      Push 0
    ${Else}
      FileClose $0
      Push 1
    ${EndIf}
  FunctionEnd

  ; Asks to close the launcher when it runs, and closes it (as its window's close button would).
  ; Leaves 1 when the exe is free, 0 when the user would rather not or it stays open.
  Function ${un}CloseLauncher
    Call ${un}ExeFree
    Pop $1
    ${If} $1 == 1
      Push 1
      Return
    ${EndIf}
    MessageBox MB_OKCANCEL|MB_ICONEXCLAMATION "$(LauncherOpen)" /SD IDOK IDOK close
    Push 0
    Return
    close:
    nsExec::Exec '"$SYSDIR\taskkill.exe" /IM ${EXE_NAME}'
    Pop $1
    ; Up to 10 s for it to quit
    StrCpy $2 0
    ${Do}
      Sleep 500
      Call ${un}ExeFree
      Pop $1
      IntOp $2 $2 + 1
      ${IfThen} $1 == 1 ${|} ${ExitDo} ${|}
    ${LoopUntil} $2 >= 20
    ${If} $1 == 1
      Push 1
      Return
    ${EndIf}
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(LauncherStillOpen)" /SD IDCANCEL IDRETRY close
    Push 0
  FunctionEnd
!macroend
!insertmacro EXE_FREE ""
!insertmacro EXE_FREE "un."

; Installing over a running launcher: it is closed first, or the user stays on the page
Function ComponentsLeave
  Call CloseLauncher
  Pop $1
  ${If} $1 != 1
    Abort
  ${EndIf}
FunctionEnd

Section "!${NAME}" SectionLauncher
  SectionIn RO
  ; In a silent install, no page came before
  Call CloseLauncher
  Pop $1
  ${If} $1 != 1
    Abort
  ${EndIf}
  SetOutPath "$INSTDIR"
  File "/oname=${EXE_NAME}" "${EXE}"
  File "${ICON_NAME}"
  ; The license of the CJK font the exe embeds
  File "/oname=${FONT_LICENSE_NAME}" "../../assets/fonts/${FONT_LICENSE_NAME}"
  ; What an update left of the exe before it (self-replace), if anything
  Delete "$INSTDIR\${EXE_NAME}.new"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateShortcut "$SMPROGRAMS\${NAME}.lnk" "$INSTDIR\${EXE_NAME}" "" "$INSTDIR\${ICON_NAME}" 0
  ; Made again below when ticked: unticked, a reinstall removes it
  Delete "$DESKTOP\${NAME}.lnk"

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "URLInfoAbout" "${WEBSITE}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${ICON_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" "$0"
SectionEnd

Section "$(DesktopShortcut)" SectionDesktop
  CreateShortcut "$DESKTOP\${NAME}.lnk" "$INSTDIR\${EXE_NAME}" "" "$INSTDIR\${ICON_NAME}" 0
SectionEnd

Section "Uninstall"
  Call un.CloseLauncher
  Pop $1
  ${If} $1 != 1
    Abort
  ${EndIf}
  Delete "$INSTDIR\${EXE_NAME}"
  Delete "$INSTDIR\${EXE_NAME}.new"
  ; The copies self-replace makes of the exe while it updates, if one was left
  Delete "$INSTDIR\.rustcraft-launcher.*.exe"
  Delete "$INSTDIR\${ICON_NAME}"
  Delete "$INSTDIR\${FONT_LICENSE_NAME}"
  Delete "$INSTDIR\uninstall.exe"
  ; Only when empty: whatever else is there stays
  RMDir "$INSTDIR"

  Delete "$SMPROGRAMS\${NAME}.lnk"
  Delete "$DESKTOP\${NAME}.lnk"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DetailPrint "$(DataKept)"
SectionEnd
