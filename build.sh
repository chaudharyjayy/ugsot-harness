#!/bin/bash
# Build the per-machine binaries: .ugsot_fast (Rust AX helper) and .ocr_bin (Vision OCR).
# The bash harness works without them (AppleScript fallback), but read/press
# paths are much faster with .ugsot_fast, and quiz options/Homework cards
# often need OCR.
set -e
cd "$(dirname "$0")"

# --- Rust helper -----------------------------------------------------------
if command -v rustc >/dev/null 2>&1; then
  echo "Building .ugsot_fast (rust)..."
  # The default (newest) SDK .tbd files can be malformed for this linker;
  # pin MacOSX15.4.sdk when present, else use whatever SDKROOT resolves to.
  SDK15=/Library/Developer/CommandLineTools/SDKs/MacOSX15.4.sdk
  if [ -d "$SDK15" ]; then
    SDKROOT="$SDK15" rustc -O -o .ugsot_fast fastpick.rs
  else
    rustc -O -o .ugsot_fast fastpick.rs
  fi
  echo "Built .ugsot_fast ($(stat -f%z .ugsot_fast 2>/dev/null || stat -c%s .ugsot_fast) bytes)"
else
  echo "rustc not found — skipping .ugsot_fast (AppleScript fallback stays active)."
  echo "Install Rust via https://rustup.rs if you want the fast path."
fi

# --- OCR helper ------------------------------------------------------------
if command -v swiftc >/dev/null 2>&1; then
  echo "Building .ocr_bin (swift/Vision)..."
  SDK15=/Library/Developer/CommandLineTools/SDKs/MacOSX15.4.sdk
  if [ -d "$SDK15" ]; then
    swiftc -O -sdk "$SDK15" -o .ocr_bin ocr.swift
  else
    swiftc -O -o .ocr_bin ocr.swift
  fi
  echo "Built .ocr_bin"
else
  echo "swiftc not found — skipping .ocr_bin (OCR readouts will be unavailable)."
fi

chmod +x ugsot build.sh
echo "Done. Try: ./ugsot quiz"
