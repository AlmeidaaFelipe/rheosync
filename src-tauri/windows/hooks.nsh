; Instala o WinFsp (necessário pro Drive Virtual) em silêncio, se ainda não existir.
!macro NSIS_HOOK_POSTINSTALL
  IfFileExists "$PROGRAMFILES32\WinFsp\bin\winfsp-x64.dll" winfsp_done
  IfFileExists "$PROGRAMFILES64\WinFsp\bin\winfsp-x64.dll" winfsp_done
  DetailPrint "Instalando WinFsp..."
  ExecWait 'msiexec /i "$INSTDIR\winfsp.msi" /qn /norestart' $0
  winfsp_done:
!macroend
