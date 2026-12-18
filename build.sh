#!/bin/bash
# Build the foreground Rust CLI and the optional macOS Vision OCR helper.
set -eu
cd "$(dirname "$0")"
SDK15=/Library/Developer/CommandLineTools/SDKs/MacOSX15.4.sdk
if [ -d "$SDK15" ]; then export SDKROOT="$SDK15"; fi
if ! command -v rustc >/dev/null 2>&1; then
  echo "Install rustc to build the ugsot CLI." >&2
  exit 1
fi
build_dir=$(mktemp -d .ugsot-build.XXXXXXXX)
trap 'rm -r "$build_dir"' EXIT
rustc --edition=2021 -O fastpick.rs -o "$build_dir/ugsot-cli"
ln -s ugsot-cli "$build_dir/.ugsot_fast"
# --- OCR helper ------------------------------------------------------------
if command -v swiftc >/dev/null 2>&1; then
  echo "Building .ocr_bin (swift/Vision)..."
  if [ -d "$SDK15" ]; then
    swiftc -O -sdk "$SDK15" -o "$build_dir/.ocr_bin" ocr.swift
  else
    swiftc -O -o "$build_dir/.ocr_bin" ocr.swift
  fi
  mv "$build_dir/.ocr_bin" .ocr_bin
else
  echo "swiftc not found — skipping .ocr_bin (OCR readouts will be unavailable)."
fi

mv "$build_dir/ugsot-cli" ugsot-cli
mv "$build_dir/.ugsot_fast" .ugsot_fast
chmod +x ugsot build.sh
echo "Built ugsot-cli. Try ./ugsot --help"
