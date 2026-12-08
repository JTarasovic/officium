#!/usr/bin/env bash
# Point apt at archive.ubuntu.com instead of the runner's default Azure mirror,
# which sometimes stalls a download for many minutes. See #6.
set -euo pipefail

pattern='mirror\+file:/etc/apt/apt-mirrors\.txt|http://azure\.archive\.ubuntu\.com/ubuntu/?'
mapfile -t files < <(grep -rlE "$pattern" /etc/apt/sources.list /etc/apt/sources.list.d 2>/dev/null || true)
if ((${#files[@]})); then
  sudo sed -i -E "s#${pattern}#http://archive.ubuntu.com/ubuntu/#g" "${files[@]}"
fi
grep -rhE '^(URIs:|deb )' /etc/apt/sources.list /etc/apt/sources.list.d 2>/dev/null | sort -u
