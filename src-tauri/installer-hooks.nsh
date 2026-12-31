; Setting up over an installed version replaces the app and nothing else. Tauri's installer would first offer
; to run the uninstaller of that version, which deletes everything the app downloaded, many gigabytes. So its
; page with that offer is passed over, and also the one for the folder: another folder would leave a second copy.
; Both pages are skipped like in passive mode. The flags for that are taken back before anything is installed,
; because they also decide about WebView2, shortcuts and the last page.
;
; A variable the template no longer has would otherwise only be a warning, and the pages would be back.
!pragma warning error 6000
!define MUI_CUSTOMFUNCTION_GUIINIT KeepInstalledVersion
; Goes to the first page after this line, the welcome page.
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE SkipPagesWhenInstalled

; Only this macro is inserted where the variables of the template exist and functions are allowed.
!macro NSIS_HOOK_PREFINISHPAGE
  Var InstalledUninstaller
  Var UpdateModeBorrowed
  Var PassiveModeBorrowed

  ; Runs once before the first page, but not in silent mode, which has no pages.
  Function KeepInstalledVersion
    ReadRegStr $InstalledUninstaller SHCTX "${UNINSTKEY}" "UninstallString"
    ${If} $InstalledUninstaller != ""
    ${AndIf} $UpdateMode <> 1
      ; Whatever the page is told, it now goes on without the uninstaller.
      StrCpy $UpdateMode 1
      StrCpy $UpdateModeBorrowed 1
    ${EndIf}
  FunctionEnd

  Function SkipPagesWhenInstalled
    ; Without its folder, on a drive that is gone for example, the user has to choose another one.
    ${If} $InstalledUninstaller != ""
    ${AndIf} ${FileExists} "$INSTDIR\*.*"
      StrCpy $PassiveMode 1
      StrCpy $PassiveModeBorrowed 1
    ${EndIf}
  FunctionEnd

  ; Sections run in the order they are declared. This one comes before those of the template.
  Section -GiveFlagsBack
    ${If} $UpdateModeBorrowed = 1
      StrCpy $UpdateMode 0
    ${EndIf}
    ${If} $PassiveModeBorrowed = 1
      StrCpy $PassiveMode 0
    ${EndIf}
  SectionEnd
!macroend

; The installer can end a running app, but then the app has no time to save what is still being typed. So the user
; closes it. In update mode the app is ending by itself, and without pages nobody could answer.
!macro NSIS_HOOK_PREINSTALL
  ${If} $UpdateMode <> 1
  ${AndIf} $PassiveMode <> 1
  ${AndIfNot} ${Silent}
    app_still_open:
    ; Opens the program for writing and changes nothing. Windows refuses with error 32 while it runs. Other
    ; errors, such as 5 for a file that is only for reading, are not about a running app.
    System::Call 'kernel32::CreateFileW(w "$INSTDIR\${MAINBINARYNAME}.exe", i 0x40000000, i 7, p 0, i 3, i 0, p 0) p .r0 ?e'
    Pop $1
    ${If} $0 <> -1
      System::Call 'kernel32::CloseHandle(p r0)'
    ${ElseIf} $1 = 32
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${PRODUCTNAME} đang mở. Hãy đóng ứng dụng để chữ đang sửa được lưu, rồi bấm nút thử lại." IDRETRY app_still_open
      Abort "${PRODUCTNAME} đang mở nên chưa cài gì."
    ${EndIf}
  ${EndIf}
!macroend

; The uninstaller only knows the files its own installer brought. This removes the engine and
; models that the app downloaded. Only folders the app itself made are deleted, because the user
; may have installed into a folder with other things in it. Cloned voices stay.
!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    RMDir /r "$INSTDIR\.update"
    RMDir /r "$INSTDIR\.dubbing-tools"
    RMDir /r "$INSTDIR\engines\llama"
    RMDir /r "$INSTDIR\engines\ffmpeg"
    RMDir /r "$INSTDIR\engines\onnxruntime-directml"
    RMDir /r "$INSTDIR\models\stt\parakeet-en"
    RMDir /r "$INSTDIR\models\stt\qwen3-asr"
    RMDir /r "$INSTDIR\models\stt\haas-ja"
    RMDir /r "$INSTDIR\models\align"
    RMDir /r "$INSTDIR\models\vad"
    RMDir /r "$INSTDIR\models\ocr"
    RMDir /r "$INSTDIR\models\separate"
    RMDir /r "$INSTDIR\models\translate"
    RMDir /r "$INSTDIR\engines\vieneu\models"
    RMDir /r "$INSTDIR\engines\vieneu\runtime"
    RMDir /r "$INSTDIR\engines\vieneu\assets"
    Delete "$INSTDIR\engines\vieneu\vieneu.exe"
    Delete "$INSTDIR\engines\vieneu\LICENSE"
    Delete "$INSTDIR\engines\vieneu\README.md"
    RMDir /r "$INSTDIR\models\stt\vietnote-78m"
    RMDir /r "$INSTDIR\models\stt\viet-asr-86m"
    ; Without /r these only go when nothing is left in them.
    RMDir "$INSTDIR\engines\vieneu\voices"
    RMDir "$INSTDIR\engines\vieneu"
    RMDir "$INSTDIR\engines"
    RMDir "$INSTDIR\models\stt"
    RMDir "$INSTDIR\models"
    RMDir "$INSTDIR"
  ${EndIf}
!macroend
