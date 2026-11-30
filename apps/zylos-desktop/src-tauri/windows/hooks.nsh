; Ganchos do instalador NSIS do Zylos (19.E6).
;
; - Antes de instalar ou desinstalar: encerra o gateway embutido (sidecar) que ainda esteja
;   rodando desta instalação, para os arquivos não ficarem presos. Só o desta pasta: um
;   zylos-gateway instalado à parte continua rodando.
; - Depois de desinstalar: se a pessoa marcou "apagar os dados do aplicativo", apaga também
;   %APPDATA%\Zylos (bancos, desktop.json, logs, diagnósticos). Numa atualização nada é apagado.

!macro ZYLOS_PARAR_GATEWAY
  nsExec::Exec `powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-Process zylos-gateway -ErrorAction SilentlyContinue | Where-Object { $$_.Path -like '$INSTDIR\*' } | Stop-Process -Force"`
  Pop $0
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro ZYLOS_PARAR_GATEWAY
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro ZYLOS_PARAR_GATEWAY
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    RMDir /r "$APPDATA\Zylos"
  ${EndIf}
!macroend
