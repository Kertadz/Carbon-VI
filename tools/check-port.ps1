# Read-only portable layout audit. Never starts the game or loads a DLL.
[CmdletBinding()]
param([string]$Path, [switch]$Suspect)
$ErrorActionPreference = 'Stop'
if (!$Path) {
    if ($Suspect) { $Path = Join-Path $env:LOCALAPPDATA 'Suspect' }
    elseif ((Split-Path $PSScriptRoot -Leaf) -eq 'CarbonVI') { $Path = Split-Path $PSScriptRoot -Parent }
    else { throw 'Specify -Path with your port or mods directory, or use -Suspect.' }
}
$root = (Get-Item -LiteralPath $Path -Force).FullName
if ((Split-Path $root -Leaf) -eq 'mods') {
    $choices = @($root)
} else {
    $choices = @(foreach ($name in 'mods','runner/mods','bin/mods','Game/mods','Larp/mods') {
        $folder = Join-Path $root $name
        if (Test-Path -LiteralPath $folder -PathType Container) { (Get-Item -LiteralPath $folder).FullName }
    })
}
if ($choices.Count -ne 1) { throw 'No unique mods directory. Specify the exact -Path from the active mod manager.' }
$mods = $choices[0]
$data = Join-Path $mods 'CarbonVI'
$issues = @()
foreach ($item in 'CarbonVI.asi','CarbonVI/player.enabled','CarbonVI/CarbonVI.toml','CarbonVI/VISE/vise_core.dll',
    'CarbonVI/VISE/vise.ini','CarbonVI/VISE/plugins/carbon_vi.asi','CarbonVI/VISE/plugins/vise-luau.asi',
    'CarbonVI/VISE/scripts/carbon_vi.luau','CarbonVI/VISE/profiles/1.0.2.1.json',
    'CarbonVI/VISE/profiles/natives.1.0.2.1.json') {
    if (!(Test-Path -LiteralPath (Join-Path $mods $item) -PathType Leaf)) { $issues += "Missing $item" }
}
foreach ($item in 'CarbonVI-Light.asi','vi_radio.asi','vi_radio.dll','vise_core.dll','VISE.asi','spotify_phone.asi','CarbonVI.dll') {
    if (Test-Path -LiteralPath (Join-Path $mods $item)) { $issues += "Possible conflict with $item" }
}
$edition = 'unknown'
if (Test-Path -LiteralPath "$data/player.enabled" -PathType Leaf) {
    $edition = (Get-Content -LiteralPath "$data/player.enabled" -TotalCount 1)
    if ($edition -notmatch '^Carbon VI \d+\.\d+\.\d+ (Duo|Spotify|Yandex)$') { $issues += 'Unexpected edition marker' }
}
[pscustomobject]@{
    Mods = $mods
    Edition = $edition
    LayoutOK = ($issues.Count -eq 0)
    Issues = $issues -join ', '
    Scope = 'Files only. Requires native ASI x64, compatible build 1.0.2.1 and Phone Glass.'
}
