#!/bin/sh
set -eu
cd "$(dirname "$0")"
OTTTTER_FRAMEWORK="${OTTTTER_FRAMEWORK:-$(cd ../../../../otttter/otttter && pwd)}"
export OTTTTER_FRAMEWORK
OTTTTER_NO_ANIMATION=1 "${OTTTTER:-otttter}" release
exec node check.mjs
