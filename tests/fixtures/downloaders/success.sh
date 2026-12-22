#!/bin/sh
directory=""
format="flac"
previous=""
for argument in "$@"; do
  if [ "$previous" = "--paths" ]; then directory="$argument"; fi
  if [ "$previous" = "--output" ] && [ -z "$directory" ]; then directory="$argument"; fi
  if [ "$previous" = "--audio-format" ] && [ "$argument" != "best" ]; then format="$argument"; fi
  previous="$argument"
done
mkdir -p "$directory"
printf '%s\n' "$@" > "$directory/arguments.txt"
printf 'test audio fixture\n' > "$directory/test.$format"
