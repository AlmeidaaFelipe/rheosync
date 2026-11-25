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
  DeleteRegKey HKCU "Software\Classes\*\shell\Rheosync.Open"
  DeleteRegKey HKCU "Software\Classes\*\shell\Rheosync.Link"
  DeleteRegKey HKCU "Software\Classes\*\shell\Rheosync.Offline"
  DeleteRegKey HKCU "Software\Classes\Directory\shell\Rheosync.Open"
  DeleteRegKey HKCU "Software\Classes\Directory\shell\Rheosync.Link"
  DeleteRegKey HKCU "Software\Classes\Directory\shell\Rheosync.Offline"
!macroend
