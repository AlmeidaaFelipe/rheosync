; Fecha o app e o rclone desta instalação antes de copiar ou apagar arquivos.
; Pede para o app sair (desmonta as unidades); se não sair, encerra. Filtra pelo
; caminho: um rclone do próprio usuário não é tocado. A pasta vai por variável de
; ambiente, nunca colada no script.
!macro CloseRheosync
  DetailPrint "Fechando o Rheosync..."
  System::Call 'kernel32::SetEnvironmentVariable(t "RHEOSYNC_DIR", t "$INSTDIR")'
  nsExec::Exec `"$SYSDIR\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -NonInteractive -Command "function find($$n) { @(Get-CimInstance Win32_Process | Where-Object { $$_.ExecutablePath -eq (Join-Path $$env:RHEOSYNC_DIR $$n) }) }; if (find 'rheosync-app.exe') { Start-Process (Join-Path $$env:RHEOSYNC_DIR 'rheosync-app.exe') '--quit'; for ($$i = 0; $$i -lt 20 -and (find 'rheosync-app.exe'); $$i++) { Start-Sleep -Milliseconds 500 } }; foreach ($$n in 'rheosync-app.exe', 'rclone.exe') { find $$n | ForEach-Object { Stop-Process -Id $$_.ProcessId -Force -ErrorAction SilentlyContinue }; for ($$i = 0; $$i -lt 20 -and (find $$n); $$i++) { Start-Sleep -Milliseconds 500 } }"`
  Pop $0
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro CloseRheosync
!macroend

; Instala o WinFsp (necessário pro Drive Virtual) em silêncio, se ainda não existir.
!macro NSIS_HOOK_POSTINSTALL
  IfFileExists "$PROGRAMFILES32\WinFsp\bin\winfsp-x64.dll" winfsp_done
  IfFileExists "$PROGRAMFILES64\WinFsp\bin\winfsp-x64.dll" winfsp_done
  DetailPrint "Instalando WinFsp..."
  ExecWait 'msiexec /i "$INSTDIR\winfsp.msi" /qn /norestart' $0
  winfsp_done:
!macroend

; Remove os itens do menu de clique direito (criados pelo app em HKCU).
!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro CloseRheosync
  DeleteRegKey HKCU "Software\Classes\*\shell\Rheosync.Open"
  DeleteRegKey HKCU "Software\Classes\*\shell\Rheosync.Link"
  DeleteRegKey HKCU "Software\Classes\*\shell\Rheosync.Offline"
  DeleteRegKey HKCU "Software\Classes\Directory\shell\Rheosync.Open"
  DeleteRegKey HKCU "Software\Classes\Directory\shell\Rheosync.Link"
  DeleteRegKey HKCU "Software\Classes\Directory\shell\Rheosync.Offline"
!macroend
