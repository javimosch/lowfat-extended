#!/bin/sh
# deno-compact — compact flutter output for LLM contexts (test-fixtures)
# stdin: raw command output
# env: LOWFAT_LEVEL, LOWFAT_SUBCOMMAND

RAW=$(cat)
LEVEL="${LOWFAT_LEVEL:-full}"
SUB="${LOWFAT_SUBCOMMAND}"

# Use lowfat binary if available, fallback to basic trimming
if command -v lowfat >/dev/null 2>&1; then
  echo "$RAW" | lowfat filter "$(dirname "$0")/filter.lf" --sub="$SUB" --level="$LEVEL"
else
  # Basic fallback
  echo "$RAW" | head -n 40
fi
