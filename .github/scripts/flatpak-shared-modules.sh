#!/bin/sh
# Fetch Flathub's shared build recipes (tray icon library and what it needs)
# at a fixed commit, next to the manifest that refers to them.
set -eu
commit=34add58f536223b780a3c9f077980cdaa51fc81f
dir=dist/flatpak/shared-modules
git init -q "$dir"
git -C "$dir" fetch -q --depth=1 https://github.com/flathub/shared-modules "$commit"
git -C "$dir" checkout -q FETCH_HEAD
