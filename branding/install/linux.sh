#!/usr/bin/env bash
set -e
cd "$(dirname "$0")"
xdg-mime install --mode user flexfoz-mime.xml
for s in 16 24 32 48 64 128 256 512; do
  xdg-icon-resource install --mode user --context mimetypes --size "$s" "../png/flexfoz-file-light-$s.png" text-x-flexfoz
done
