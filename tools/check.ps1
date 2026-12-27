# Run from any directory. Cargo must use the repository's rustup toolchain.
$ErrorActionPreference = 'Stop'

function Invoke-JourneyCargo {
    param([string[]]$CargoArgs)
    Write-Host ('> cargo ' + ($CargoArgs -join ' '))
    & cargo @CargoArgs
    if ($LASTEXITCODE -ne 0) {
        throw "cargo $($CargoArgs[0]) failed with exit code $LASTEXITCODE"
    }
}

Push-Location (Join-Path $PSScriptRoot '..')
try {
    if (-not (Test-Path -LiteralPath 'Cargo.lock' -PathType Leaf)) {
        throw 'Missing Cargo.lock. Run cargo check --workspace first, review Cargo.lock and commit it.'
    }

    Invoke-JourneyCargo -CargoArgs @('fmt', '--all', '--', '--check')
    Invoke-JourneyCargo -CargoArgs @('clippy', '--workspace', '--all-targets', '--locked', '--', '-D', 'warnings')
    Invoke-JourneyCargo -CargoArgs @('test', '--workspace', '--locked')

    # Check just the server graph for this target. A shared lockfile contains both apps.
    $serverTree = Invoke-JourneyCargo -CargoArgs @('tree', '--locked', '--color', 'never', '-p', 'journey-server', '--edges', 'normal,build', '--prefix', 'none')
    $forbidden = @($serverTree | Where-Object { $_ -match '^\s*(journey-client|bevy_render|bevy_winit)(\s|$)' })
    if ($forbidden.Count -gt 0) {
        throw ("Headless server depends on client or graphics packages: $($forbidden -join ', '). Inspect cargo tree -p journey-server --edges normal,build.")
    }

    # Separate builds expose missing features that a workspace-wide build can hide.
    Invoke-JourneyCargo -CargoArgs @('build', '--locked', '-p', 'journey-server')
    Invoke-JourneyCargo -CargoArgs @('build', '--locked', '-p', 'journey-client')
    Write-Host 'Workspace checks passed. Confirm actual test coverage separately.'
}
finally {
    Pop-Location
}
