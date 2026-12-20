$productDirectory = Get-Item -LiteralPath $PSScriptRoot
$resolved = $productDirectory.ResolveLinkTarget($true)
$canonical = if ($resolved) { $resolved.FullName } else { $productDirectory.FullName }
& (Join-Path (Split-Path $canonical -Parent) 'scripts/wing.ps1') mesocosm @args
exit $LASTEXITCODE
