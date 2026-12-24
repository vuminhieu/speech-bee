#!/usr/bin/env bash
# Download the TTS engine and STT models used for the technical trial.
# Every revision and SHA-256 is pinned; files already present and valid are skipped.
# Usage: bash scripts/download-test-assets.sh
set -uo pipefail
cd "$(dirname "$0")/.."

HF=https://huggingface.co
VIETNOTE=$HF/Kaisye/VietNote-Zipformer-78M-Streaming/resolve/250d1d7194f0f19daf9897ee9229a6f0d83f4bad
VIETASR=$HF/coflar-ai/viet-asr/resolve/49150f8afd7d27527420fd172ae84d965e1b55d4
VIENEU=https://github.com/vuisme/VieNeu-TTS-Rust/releases/download/v0.2.6
VN=models/stt/vietnote-78m
VA=models/stt/viet-asr-86m

# fetch <url> <destination> <sha256, or "-" when the source publishes none>
fetch() {
  local url=$1 dest=$2 sum=$3
  if [ -f "$dest" ] && { [ "$sum" = "-" ] || echo "$sum  $dest" | sha256sum -c --status; }; then echo "skip $dest"; return; fi
  mkdir -p "$(dirname "$dest")"
  curl -fsSL --retry 3 -o "$dest.part" "$url" || { echo "FAIL download $dest"; return 1; }
  if [ "$sum" != "-" ] && ! echo "$sum  $dest.part" | sha256sum -c --status; then echo "FAIL checksum $dest"; rm -f "$dest.part"; return 1; fi
  mv "$dest.part" "$dest" && echo "ok   $dest"
}

pids=()
bg() { fetch "$@" & pids+=($!); }
bg $VIENEU/vieneu-windows-x86_64.zip engines/downloads/vieneu-windows-x86_64-v0.2.6.zip 0a4640c7d27994735e3fa334f996b7d70d1869ef818833ab815079a1dc529fbd
bg $VIETNOTE/LICENSE $VN/LICENSE -
bg $VIETNOTE/bpe.model $VN/bpe.model 0534a242b49e7d82e751f454645dc8211870955f9da0c57fe480f0eb345ab8af
bg $VIETNOTE/offline/int8/encoder.int8.onnx $VN/offline/encoder.int8.onnx bc440fb01c57a5ed74c8aab81bcdc6eb85b328c8a3eb275c231c7d103e809101
bg $VIETNOTE/offline/int8/decoder.int8.onnx $VN/offline/decoder.int8.onnx 0fd78fc6dc39f1df63431e25c4f0ac2bdedce816e6ea5de6009f369be399221a
bg $VIETNOTE/offline/int8/joiner.int8.onnx $VN/offline/joiner.int8.onnx 5ab3c31a61a5d12f2820f2b966a25cc90a1189e150992beaed2b89a09c7b99c5
bg $VIETNOTE/offline/int8/tokens.txt $VN/offline/tokens.txt -
bg $VIETNOTE/streaming/int8/encoder.int8.onnx $VN/streaming/encoder.int8.onnx 7fdfba7c964ee4d0c2acbe9bc83c0aafdcb7632ad7df41f51f0810b21b26c746
bg $VIETNOTE/streaming/int8/decoder.int8.onnx $VN/streaming/decoder.int8.onnx 0fd78fc6dc39f1df63431e25c4f0ac2bdedce816e6ea5de6009f369be399221a
bg $VIETNOTE/streaming/int8/joiner.int8.onnx $VN/streaming/joiner.int8.onnx 5ab3c31a61a5d12f2820f2b966a25cc90a1189e150992beaed2b89a09c7b99c5
bg $VIETNOTE/streaming/int8/tokens.txt $VN/streaming/tokens.txt -
bg $VIETNOTE/punct/model.int8.onnx $VN/punct/model.int8.onnx e43e7d3f7c98081eef942159afac4fb00220fb11f5bee388b918912c26c94b6c
bg $VIETNOTE/punct/tokenizer/tokenizer.json $VN/punct/tokenizer/tokenizer.json b2d76d9a8119a217e0a6665c5945b73acc798ad9d2e66afcac2bc47f63e9ef8a
bg $VIETNOTE/punct/tokenizer/tokenizer_config.json $VN/punct/tokenizer/tokenizer_config.json -
bg $VIETNOTE/punct/config.json $VN/punct/config.json -
bg $VIETNOTE/punct/mixed_case.json $VN/punct/mixed_case.json -
bg $VIETASR/int8/encoder.int8.onnx $VA/encoder.int8.onnx 571b7801b887b1ec65630ef3adcf6c3fed610ccdaf4b8c4f8af9d2bbe558331d
bg $VIETASR/int8/decoder.int8.onnx $VA/decoder.int8.onnx 7158b5a057fc56a03df5a95ebc5307d5a58bd67c3180b80c4068056104a9d41c
bg $VIETASR/int8/joiner.int8.onnx $VA/joiner.int8.onnx 857ed7495ac0d7b109fe881a45ed56e0b54de279adc35c9364bfc721358f599a
bg $VIETASR/int8/tokens.txt $VA/tokens.txt -

status=0
for p in "${pids[@]}"; do wait "$p" || status=1; done
[ $status = 0 ] || { echo "Some downloads failed"; exit 1; }
echo "All pinned downloads verified"

# The engine fetches its own model and voice-cloning files into engines/vieneu/models.
# It follows the "main" revision, so these files are not pinned by this script.
if [ ! -f engines/vieneu/vieneu.exe ]; then
  mkdir -p engines/vieneu
  unzip -q engines/downloads/vieneu-windows-x86_64-v0.2.6.zip -d engines/vieneu || exit 1
fi
./engines/vieneu/vieneu.exe download --model base --with-clone
