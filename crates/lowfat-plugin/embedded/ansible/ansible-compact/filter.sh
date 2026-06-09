#!/bin/sh
# ansible-compact — compact ansible output for LLM contexts
# This is a shell-based fallback. The primary filter is filter.lf.
# stdin: raw command output
# env: LOWFAT_LEVEL, LOWFAT_SUBCOMMAND

RAW=$(cat)
LEVEL="${LOWFAT_LEVEL:-full}"
SUB="${LOWFAT_SUBCOMMAND}"

# Use lowfat binary if available, fallback to basic head/tail
if command -v lowfat >/dev/null 2>&1; then
  echo "$RAW" | lowfat filter "$(dirname "$0")/filter.lf" --sub="$SUB" --level="$LEVEL"
else
  # Basic fallback
  echo "$RAW" | head -n 40
fi
