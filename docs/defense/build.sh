#!/bin/sh
# Renders the PlantUML diagrams and builds obhajoba.pdf; needs plantuml, pandoc, and typst.
set -e
cd "$(dirname "$0")"
plantuml -charset UTF-8 -tsvg diagrams/*.puml
pandoc obhajoba.md -o obhajoba.pdf --pdf-engine=typst --toc
