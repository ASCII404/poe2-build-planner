; Installer hooks (bundle.windows.nsis.installerHooks in tauri.release.conf.json).

; No questions: the installer always runs as if started with /P (passive). It
; skips the welcome, licence, folder and Start menu pages and shows only its
; progress bar: installs for the current user into the default folder, adds
; Start menu and desktop shortcuts, replaces an older version by itself, then
; starts the app. Tauri's template reads /P in .onInit; this sets the same flag
; in .onGUIInit, which runs after it and before the first page. The define has
; to come before the first page (here, at the top); the function uses the
; template's $PassiveMode, so it's declared later, where the pages are.
!define MUI_CUSTOMFUNCTION_GUIINIT ExileAtlasNoQuestions
!macro NSIS_HOOK_PREFINISHPAGE
  Function ExileAtlasNoQuestions
    StrCpy $PassiveMode 1
  FunctionEnd
!macroend

; Right after installing: find Path of Exile 2 and import item pictures, the
; Atlas tree and keyword tooltips from it (read-only), so they're ready on
; first start. Skipped when already imported (updates). Never fails the
; install: if the game isn't found, the app asks for the folder later.
;
; Then: the app was called "PoE2 Build Planner" up to v0.1.2. Windows keeps an
; install under its product name, so this installer (and the Update button,
; which runs it) installs "Exile Atlas" next to an old copy instead of over
; it. When an old copy is installed in another folder, its own uninstaller is
; run silently to remove its files, shortcuts and Apps & features entry. Your
; builds, settings and imported game data are kept: they live in a folder named
; after the app's identifier (dev.poe2buildplanner.desktop), which didn't change.
!macro NSIS_HOOK_POSTINSTALL
  DetailPrint "Looking for Path of Exile 2 to import item pictures, the Atlas tree and keyword tooltips (read-only, can take a minute)..."
  nsExec::ExecToLog '"$INSTDIR\${MAINBINARYNAME}.exe" --import-game-data --if-missing'
  Pop $0

  ReadRegStr $1 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PoE2 Build Planner" "InstallLocation"
  ; Stored with quotes around it.
  StrCpy $2 $1 1
  ${If} $2 == '"'
    StrCpy $1 $1 "" 1
    StrCpy $1 $1 -1
  ${EndIf}
  ${If} $1 != ""
  ${AndIf} $1 != $INSTDIR
  ${AndIf} ${FileExists} "$1\uninstall.exe"
    DetailPrint "Removing the old PoE2 Build Planner install from $1 (your builds and settings are kept)..."
    ; _?= runs the uninstaller in place, so ExecWait waits for it.
    ExecWait '"$1\uninstall.exe" /S _?=$1' $0
    Delete "$1\uninstall.exe"
    RMDir "$1"
  ${ElseIf} $1 != ""
    ; Installed over the old copy's folder: the old uninstaller was replaced,
    ; so tidy up its leftovers by hand.
    DetailPrint "Removing PoE2 Build Planner's old shortcuts and entry..."
    Delete "$INSTDIR\PoE2 Build Planner.exe"
    Delete "$SMPROGRAMS\PoE2 Build Planner.lnk"
    Delete "$DESKTOP\PoE2 Build Planner.lnk"
    DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\PoE2 Build Planner"
  ${EndIf}

  ; Start the app (there's no finish page to offer it). Not for silent
  ; installs, and not when the Update button runs this (/UPDATE) or asks for
  ; a restart itself (/R): the template starts it then.
  ${GetOptions} $CMDLINE "/R" $3
  ${If} ${Errors}
  ${AndIfNot} ${Silent}
  ${AndIf} $UpdateMode <> 1
    nsis_tauri_utils::RunAsUser "$INSTDIR\${MAINBINARYNAME}.exe" ""
  ${EndIf}
!macroend
