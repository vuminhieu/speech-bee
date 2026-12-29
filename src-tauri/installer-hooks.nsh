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
