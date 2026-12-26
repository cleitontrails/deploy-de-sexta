#!/usr/bin/env bash
# Falas do Gerente: Kokoro-82M (Apache 2.0), voz am_fenrir, com efeito "possuído" e PS1.
# Uso: tools/generate_manager_voice.sh   (precisa de docker, curl e ffmpeg)
# O áudio não diz nomes: eles ficam só na legenda, vinda de resources/names.tres.
set -euo pipefail
cd "$(dirname "$0")/.."

API=http://127.0.0.1:8799
MODEL=speaches-ai/Kokoro-82M-v1.0-ONNX
tmp=$(mktemp -d)
trap 'docker rm -f kokoro-voz >/dev/null 2>&1; rm -rf "$tmp"' EXIT

docker rm -f kokoro-voz >/dev/null 2>&1 || true
docker run -d --name kokoro-voz -p 127.0.0.1:8799:8000 \
  -v kokoro-hf:/home/ubuntu/.cache/huggingface/hub \
  ghcr.io/speaches-ai/speaches:latest-cpu >/dev/null
for _ in $(seq 60); do curl -sf $API/health >/dev/null && break; sleep 2; done
curl -sf -X POST $API/v1/models/$MODEL >/dev/null

fala() { # nome texto [velocidade]
  curl -sf -o "$tmp/raw.wav" $API/v1/audio/speech -H 'content-type: application/json' \
    -d "{\"model\":\"$MODEL\",\"voice\":\"am_fenrir\",\"input\":\"$2\",\"response_format\":\"wav\",\"speed\":${3:-0.72}}"
  ffmpeg -loglevel error -y -i "$tmp/raw.wav" -filter_complex "
    [0]aresample=24000,asplit=3[a][b][c];
    [a]asetrate=19200,aresample=24000,atempo=1.25[m];
    [b]asetrate=17040,aresample=24000,atempo=1/0.71,adelay=35,volume=0.6[d];
    [c]afftfilt=real='hypot(re,im)*cos(random(0)*6.28)':imag='hypot(re,im)*sin(random(1)*6.28)':win_size=512:overlap=0.75,volume=0.9,adelay=60[w];
    [m][d][w]amix=inputs=3:duration=first:normalize=0,aecho=0.8:0.7:55:0.3,apad=pad_dur=0.4,alimiter=limit=0.9" \
    "$tmp/mix.wav"
  ffmpeg -loglevel error -y -i "$tmp/mix.wav" -ac 1 -ar 11025 -c:a adpcm_ima_wav "$tmp/ps1.wav"
  ffmpeg -loglevel error -y -i "$tmp/ps1.wav" -ar 22050 -c:a pcm_s16le -bitexact "assets/sounds/$1.wav"
  echo "$1"
}

fala voice_minutinho   "Got a minute?"
fala voice_alinhamento "Just a quick sync..."
fala voice_online      "I saw you online..."
fala voice_achei       "Found you!" 0.85
fala voice_rapidinho   "It will be real quick!" 0.85
fala voice_cade        "Where are you?"
fala voice_sistema     "It's about the system."
fala voice_despesas    "I saw you didn't file it."
fala voice_convocacao  "I sent you an invite."
fala voice_sei         "I know you are online."
fala voice_quem        "Who let him out?"
fala voice_onde        "Where are you going? I didn't release anyone."
fala voice_saida       "Nobody leaves without talking to me." 0.8
