# Delete target\debug and target\release once either is over the limit, in GB:
# Cargo never removes old artifacts itself (#168). prune-target.sh is the same
# for Linux and macOS.
param([int]$Limit = 20)

$dirs = [ordered]@{ dev = 'target\debug'; release = 'target\release' }
foreach ($name in $dirs.Keys) {
    $dir = $dirs[$name]
    if (-not (Test-Path $dir)) { continue }
    $bytes = (Get-ChildItem $dir -Recurse -File -Force -ErrorAction SilentlyContinue |
        Measure-Object Length -Sum).Sum
    $size = [math]::Floor($bytes / 1GB)
    if ($size -lt $Limit) { continue }
    Write-Host "$dir is $size GB (limit $Limit): deleting it, the next build starts from scratch"
    cargo clean --profile $name
    # Windows can't delete a running program, such as the app from mise run app
    if ($LASTEXITCODE -ne 0) { Write-Host "warning: couldn't delete all of $dir (is the app running?)" }
}
exit 0
