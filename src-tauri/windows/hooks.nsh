!macro STOP_MCP
  nsis_tauri_utils::KillProcessCurrentUser "strevo-mcp.exe"
  Pop $R0
  Sleep 300
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro STOP_MCP
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro STOP_MCP
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    DeleteRegKey HKCU "Software\Classes\AppUserModelId\${BUNDLEID}"
  ${EndIf}
!macroend
