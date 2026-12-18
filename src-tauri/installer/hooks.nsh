!include "FileFunc.nsh"

!define TVC_CABLE_DIR "${__FILEDIR__}\..\target\vb-cable"

LangString TVCAsk 1033 "Install VB-CABLE to send speech to Discord? Windows will need a restart.$\r$\n$\r$\nVB-CABLE by VB-Audio is donationware. All contributions are welcome at www.vb-cable.com."
LangString TVCAsk 1049 "Установить VB-CABLE для передачи озвучки в Discord? Затем потребуется перезагрузить Windows.$\r$\n$\r$\nVB-CABLE от VB-Audio распространяется как Donationware. Поддержать разработчика можно на www.vb-cable.com."
LangString TVCReboot 1033 "VB-CABLE installed. Restart Windows, then select CABLE Output in the chat and as your input device in Discord. Keep your headphones or speakers as the default Windows output."
LangString TVCReboot 1049 "VB-CABLE установлен. Перезагрузите Windows, затем выберите CABLE Output в чате и для ввода в Discord. В Windows оставьте наушники или динамики устройством вывода по умолчанию."
LangString TVCFailure 1033 "Chat installed. Could not confirm VB-CABLE installation. Local playback is available. Restart Windows and check for CABLE Output. If missing, run setup again."
LangString TVCFailure 1049 "Чат установлен. Не удалось подтвердить установку VB-CABLE. Локальное воспроизведение доступно. Перезагрузите Windows. Если CABLE Output не появится, повторите установку."

!macro TVC_CHECK_CABLE
  ReadRegStr $0 HKLM "SYSTEM\CurrentControlSet\Services\VBAudioVACMME" "ImagePath"
  ${If} $0 == ""
    ReadRegStr $0 HKLM "SYSTEM\CurrentControlSet\Services\VB-Cable" "ImagePath"
  ${EndIf}
  ClearErrors
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ${If} $UpdateMode != 1
  ${AndIf} $PassiveMode != 1
    Push $0
    !insertmacro TVC_CHECK_CABLE
    ${If} $0 == ""
      ${If} ${Silent}
        ${GetOptions} $CMDLINE "/VBCABLE" $0
        IfErrors tvc_done
      ${Else}
        MessageBox MB_YESNO|MB_ICONQUESTION "$(TVCAsk)" /SD IDNO IDNO tvc_done
      ${EndIf}
      InitPluginsDir
      SetOutPath "$PLUGINSDIR\VB-CABLE"
      File /r "${TVC_CABLE_DIR}\*"
      ExecWait '"$PLUGINSDIR\VB-CABLE\VBCABLE_Setup_x64.exe" -i -h' $0
      SetOutPath "$INSTDIR"
      !insertmacro TVC_CHECK_CABLE
      ${If} $0 == ""
        ${If} ${Silent}
          SetErrorLevel 1603
        ${Else}
          MessageBox MB_OK|MB_ICONEXCLAMATION "$(TVCFailure)" /SD IDOK
        ${EndIf}
      ${Else}
        SetRebootFlag true
        ${If} ${Silent}
          SetErrorLevel 3010
        ${Else}
          MessageBox MB_OK|MB_ICONINFORMATION "$(TVCReboot)" /SD IDOK
        ${EndIf}
      ${EndIf}
    ${EndIf}
    tvc_done:
    Pop $0
    ClearErrors
  ${EndIf}
!macroend
