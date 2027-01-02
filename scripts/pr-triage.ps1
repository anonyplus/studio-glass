<#
.SYNOPSIS
    Advisory Pull Request triage evaluator for Studio Glass (read-only).
#>
[CmdletBinding()]
param()

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

function Test-StudioGlassTitle {
    param([string]$PrTitle)
    $clean = ($PrTitle -replace '\s*\(#\d+\)\s*$', '').Trim()
    if ($clean -notmatch '^(feat|fix|perf|refactor|test|docs|build|ci|chore|style|revert)\([a-z0-9][a-z0-9-]*\)!?: [a-z0-9].*$') {
        return $false
    }
    return (-not $clean.EndsWith('.'))
}

function Get-StudioGlassAreas {
    param([string[]]$Files)
    $areas = [System.Collections.Generic.HashSet[string]]::new([System.StringComparer]::OrdinalIgnoreCase)
    foreach ($f in $Files) {
        $p = ($f -replace '\\', '/').Trim()
        if ($p -eq 'src/glass.rs' -or $p -eq 'src/theme.rs') { [void]$areas.Add('optics') }
        if ($p -eq 'src/controls.rs' -or $p -eq 'src/feedback.rs') { [void]$areas.Add('controls') }
        if ($p -eq 'src/nav.rs') { [void]$areas.Add('navigation') }
        if ($p -eq 'src/layout.rs') { [void]$areas.Add('layout') }
        if ($p -like 'docs/*' -or $p -like '*.md') { [void]$areas.Add('documentation') }
    }
    return @($areas | Sort-Object)
}
