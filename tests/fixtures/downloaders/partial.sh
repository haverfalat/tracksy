#!/bin/sh
previous=""
for argument in "$@"; do
  if [ "$previous" = "--output" ]; then
    printf 'partial audio fixture\n' > "$argument/partial.flac"
    exit 1
  fi
  previous="$argument"
done
exit 1
