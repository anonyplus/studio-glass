Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"
. (Join-Path $PSScriptRoot "..\pr-triage.ps1")

if (-not (Test-StudioGlassTitle "fix(optics): calibrate light mode glass material")) { throw "Valid title rejected" }
if (Test-StudioGlassTitle "Fix optics.") { throw "Invalid title accepted" }
$areas = Get-StudioGlassAreas @("src/theme.rs", "src/nav.rs", "src/controls.rs")
if (-not ($areas -contains "optics" -and $areas -contains "navigation" -and $areas -contains "controls")) {
    throw "Area mapping failed: $($areas -join ',')"
}
Write-Host "studio-glass pr-triage.tests.ps1: all assertions passed."
