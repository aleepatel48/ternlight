#!/bin/sh
set -eu
cd "$(dirname "$0")"
mkdir -p build
blood check
blood test
blood build ternlight.intent --emit staticlib --release -o build/libpolicy.a
compile() {
  rustc --edition=2021 main.rs -L native=build -l static=policy \
    -l dylib:+verbatim=libwebkit2gtk-4.1.so.0 -l dylib:+verbatim=libgtk-3.so.0 \
    -l dylib:+verbatim=libgdk-3.so.0 -l dylib:+verbatim=libgobject-2.0.so.0 \
    -l dylib:+verbatim=libglib-2.0.so.0 "$@"
}
compile --test -o build/tests
build/tests
compile -C opt-level=3 -C lto=fat -C codegen-units=1 -C panic=abort -C strip=symbols -o build/ternlight
