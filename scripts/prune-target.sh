#!/usr/bin/env bash
# Delete target/debug and target/release once either is over the limit, in GB:
# Cargo never removes old artifacts itself (#168). prune-target.ps1 is the same
# for Windows.
set -euo pipefail

limit=${1:-20}
for profile in dev release; do
  dir=target/$profile
  if [[ $profile == dev ]]; then dir=target/debug; fi
  [[ -d $dir ]] || continue
  size=$(($(du -sk "$dir" | cut -f1) / 1024 / 1024))
  ((size >= limit)) || continue
  echo "$dir is $size GB (limit $limit): deleting it, the next build starts from scratch"
  cargo clean --profile "$profile" || echo "warning: couldn't delete all of $dir" >&2
done
