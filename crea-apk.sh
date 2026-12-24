#!/bin/sh
# Crea l'APK firmato. Servono ANDROID_HOME, NDK_HOME e la Tauri CLI; firma.jks e firma.password stanno accanto a questo file.
# Uso: ./crea-apk.sh [bersagli]   (predefiniti: aarch64 armv7)
set -eu
cd "$(dirname "$0")"
qui=$PWD
[ -f firma.jks ] || { echo "Manca firma.jks: senza la chiave l'APK non si può firmare." >&2; exit 1; }
(cd crates/app && tauri android build --apk --target ${*:-aarch64 armv7})
grezzo=$(ls -t crates/app/gen/android/app/build/outputs/apk/universal/release/*-unsigned.apk | head -1)
strumenti=$(ls -d "$ANDROID_HOME"/build-tools/* | sort -V | tail -1)
mkdir -p build
"$strumenti/zipalign" -f -P 16 4 "$grezzo" build/Finora.apk
"$strumenti/apksigner" sign --ks "$qui/firma.jks" --ks-pass "file:$qui/firma.password" build/Finora.apk
"$strumenti/apksigner" verify --print-certs build/Finora.apk
"$strumenti/aapt" dump badging build/Finora.apk | grep "^package"
v=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
"$strumenti/aapt" dump badging build/Finora.apk | grep -q "versionName='$v'" || { echo "La versione dell'APK non è $v" >&2; exit 1; }
