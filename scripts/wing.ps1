$Product = if ($args.Count -gt 0) { $args[0] } else { '' }
if ($Product -notin @('isocosm', 'mesocosm', 'eponym', 'formats', 'integration')) {
    throw 'Usage: wing.ps1 <isocosm|mesocosm|eponym|formats|integration> [cargo arguments]'
}
$CargoArguments = @($args | Select-Object -Skip 1)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path $PSScriptRoot -Parent
$workspacePath = switch ($Product) {
    'isocosm' { $repoRoot }
    'formats' { Join-Path $repoRoot 'shared/wing-formats' }
    'integration' { Join-Path $repoRoot 'shared/wing-integration' }
    default { Join-Path $repoRoot $Product }
}
$localConfig = Join-Path $repoRoot '.cargo/tabletop-local.toml'
$cargoPrefix = @()
if ($Product -eq 'isocosm' -and (Test-Path -LiteralPath $localConfig)) {
    $cargoPrefix = @('--config', $localConfig)
}
if (-not $CargoArguments) { $CargoArguments = @('check') }
Push-Location -LiteralPath $workspacePath
try {
    # A virtual root now spans all three products. Keep the product shortcuts
    # package-scoped unless callers supplied package or workspace selectors.
    if ($CargoArguments[0] -in @('build','check','clippy','test','doc','bench','run') -and
        -not ($CargoArguments -match '^(?:-p.*|--package(?:=.*)?|--all|--workspace)$')) {
        $defaults = switch ($Product) {
            'isocosm' { if ($CargoArguments[0] -eq 'run') { 'isocosm-genet' } else { 'isocosm-*'; 'isonetry'; 'campaign-*' } }
            'formats' { 'wing-formats' }
            'integration' { 'wing-integration' }
            default { if ($CargoArguments[0] -eq 'run') { if ($Product -eq 'eponym') { 'eponym-client' } else { 'mesocosm-genet' } } else { $Product; "$Product-*" } }
        }
        $select = foreach ($package in $defaults) { '-p'; $package }
        $CargoArguments = @($CargoArguments[0]) + @($select) + @($CargoArguments | Select-Object -Skip 1)
    }
    & cargo @cargoPrefix @CargoArguments
    $result = $LASTEXITCODE
} finally {
    Pop-Location
}
exit $result
