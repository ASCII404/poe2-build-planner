; Installer hooks (bundle.windows.nsis.installerHooks in tauri.release.conf.json).

; Right after installing: find Path of Exile 2 and import item pictures, the
; Atlas tree and keyword tooltips from it (read-only), so they're ready on
; first start. Skipped when already imported (updates). Never fails the
; install: if the game isn't found, the app asks for the folder later.
!macro NSIS_HOOK_POSTINSTALL
  DetailPrint "Looking for Path of Exile 2 to import item pictures, the Atlas tree and keyword tooltips (read-only, can take a minute)..."
  nsExec::ExecToLog '"$INSTDIR\${MAINBINARYNAME}.exe" --import-game-data --if-missing'
  Pop $0
!macroend
