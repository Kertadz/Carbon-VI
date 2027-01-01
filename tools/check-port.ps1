# Read-only check. Never launch a game, load an ASI or edit settings.
[CmdletBinding()]
param([string]$Path, [switch]$Suspect, [switch]$Auto)
$ErrorActionPreference = 'Stop'

function Get-CarbonPort([string]$Root) {
    foreach ($pair in @(
        @('tequila.exe','Tequila'), @('native/tequila.exe','Tequila Native'),
        @('vodka-continued.exe','VODKA Continued'), @('vodka.exe','VODKA'),
        @('suspect.exe','Suspect'), @('larp.exe','LARP')
    )) {
        if (Test-Path -LiteralPath (Join-Path $Root $pair[0]) -PathType Leaf) { return $pair[1] }
    }
    if ((Split-Path $Root -Leaf) -eq 'Suspect') { return 'Suspect' }
    return 'Другой порт'
}

function Get-CarbonReport([string]$Mods) {
    $port = Get-CarbonPort (Split-Path $Mods -Parent)
    $full = Test-Path -LiteralPath "$Mods/CarbonVI.asi" -PathType Leaf
    $light = Test-Path -LiteralPath "$Mods/CarbonVI-Light.asi" -PathType Leaf
    $issues = @()
    $edition = 'Нет Carbon VI'
    $log = $null
    $conflicts = @('vi_radio.asi','vi_radio.dll','yandex_radio.asi','yandex_radio.dll','spotifyradio.asi','spotify_radio.asi','CarbonVI.dll')
    if ($full) {
        $conflicts += @('CarbonVI-Light.asi','vise_core.dll','VISE.asi','spotify_phone.asi')
        $data = Join-Path $Mods 'CarbonVI'
        $edition = 'Carbon VI'
        $log = "$data/CarbonVI.log"
        foreach ($item in 'player.enabled','CarbonVI.toml','VISE/vise_core.dll','VISE/vise.ini',
            'VISE/plugins/carbon_vi.asi','VISE/plugins/vise-luau.asi','VISE/scripts/carbon_vi.luau',
            'VISE/profiles/1.0.2.1.json','VISE/profiles/natives.1.0.2.1.json') {
            if (!(Test-Path -LiteralPath (Join-Path $data $item) -PathType Leaf)) { $issues += "Нет $item" }
        }
        if (Test-Path -LiteralPath "$data/player.enabled" -PathType Leaf) {
            $edition = Get-Content -LiteralPath "$data/player.enabled" -TotalCount 1
            if ($edition -notmatch '^Carbon VI \d+\.\d+\.\d+ (Duo|Spotify|Yandex)$') { $issues += 'Проверьте player.enabled' }
        }
    } elseif ($light) {
        $log = "$Mods/CarbonVI-Light.log"
        $edition = 'Carbon VI Light'
        if (Test-Path -LiteralPath "$Mods/CarbonVI-Light/edition.txt" -PathType Leaf) {
            $edition = Get-Content -LiteralPath "$Mods/CarbonVI-Light/edition.txt" -TotalCount 1
        }
    } else { $issues += 'Установите один архив в mods' }
    foreach ($item in $conflicts) {
        if (Test-Path -LiteralPath (Join-Path $Mods $item) -PathType Leaf) {
            $issues += "Возможный конфликт с $item. Проверьте список включённых модов."
        }
    }
    $events = @()
    if ($log -and (Test-Path -LiteralPath $log -PathType Leaf)) {
        foreach ($line in Get-Content -LiteralPath $log -Tail 250 -Encoding UTF8) {
            if ($line -match 'Carbon VI( Light)? [0-9.]+ started') { $events = @() }
            if ($line -match 'Carbon VI \[[PAVR]\d+\]') { $events += $line.Trim() }
        }
    }
    $phone = ''
    if ($full -and (Test-Path -LiteralPath "$data/VISE/vise.log" -PathType Leaf)) {
        foreach ($line in Get-Content -LiteralPath "$data/VISE/vise.log" -Tail 400 -Encoding UTF8) {
            if ($line -match 'bootstrap started') { $phone = '' }
            if ($line -match 'signature mismatch phone\.lock') { $phone = '[LOCK] В Suspect Classic закройте игру и лаунчер и запустите Start-Suspect-VISE.cmd.' }
            if ($phone.StartsWith('[LOCK]')) { continue }
            if ($line -match 'phone=unavailable|phone app registration failed') { $phone = 'Телефон недоступен. Проверьте совместимость VISE и отключите второй экземпляр VISE.' }
            if ($line -match 'Carbon VI: phone app registered') { $phone = 'Приложение зарегистрировано' }
            if ($line -match 'Carbon VI: frame drawn to the phone texture') { $phone = '[GLASS] Плеер отрисован на текстуре телефона.' }
            if ($line -match 'Carbon VI: frame drawn via VISE screen_rect') { $phone = '[PANEL] Для 3D-телефона выберите Portable с Phone Glass.' }
            if ($line -match 'Carbon VI: (phone texture was not available|drawing player failed)') { $phone = '[DRAW] Не удалось вывести плеер на телефон.' }
        }
    }
    [pscustomobject]@{
        Port = $port
        Mods = $Mods
        Edition = $edition
        LayoutOK = ($issues.Count -eq 0)
        Issues = $issues -join ' '
        Phone = $phone
        Events = ($events | Select-Object -Last 6) -join [Environment]::NewLine
        Scope = 'Проверка файлов и последних логов. Совместимость игры проверяется при запуске.'
    }
}

if ($Suspect) { $Path = Join-Path $env:LOCALAPPDATA 'Suspect' }
$local = (Split-Path $PSScriptRoot -Leaf) -in 'CarbonVI','CarbonVI-Light'
if (!$Path -and !$Auto -and $local) { $Path = Split-Path $PSScriptRoot -Parent }
if ($Path) {
    $root = (Get-Item -LiteralPath $Path -Force).FullName
    if ((Split-Path $root -Leaf) -eq 'mods') { Get-CarbonReport $root; return }
    $choices = @(foreach ($name in 'mods','runner/mods','bin/mods','Game/mods','Larp/mods') {
        $folder = Join-Path $root $name
        if (Test-Path -LiteralPath $folder -PathType Container) { (Get-Item -LiteralPath $folder).FullName }
    })
    if ($choices.Count -ne 1) { throw 'Укажите точную папку mods через -Path.' }
    Get-CarbonReport $choices[0]
    return
}
# Search standard locations one level deep. No recursive drive scans.
$paths = @(
    if ($local) { Split-Path $PSScriptRoot -Parent }
    Join-Path $env:LOCALAPPDATA 'Suspect/mods'
    Join-Path $env:USERPROFILE 'AppData/Local/Suspect/mods'
    foreach ($base in [Environment]::GetFolderPath('DesktopDirectory'), "$env:USERPROFILE/Games", 'C:/Games', 'D:/Games') {
        if (!$base -or !(Test-Path -LiteralPath $base -PathType Container -ErrorAction SilentlyContinue)) { continue }
        foreach ($folder in Get-ChildItem -LiteralPath $base -Directory -Attributes !ReparsePoint -ErrorAction SilentlyContinue) {
            $candidate = Join-Path $folder.FullName 'mods'
            if ((Test-Path -LiteralPath $candidate -PathType Container) -and
                ((Get-CarbonPort $folder.FullName) -ne 'Другой порт' -or
                (Test-Path -LiteralPath "$candidate/CarbonVI.asi") -or (Test-Path -LiteralPath "$candidate/CarbonVI-Light.asi"))) { $candidate }
        }
    }
)
$found = @(foreach ($folder in $paths) {
    if (Test-Path -LiteralPath $folder -PathType Container) { (Get-Item -LiteralPath $folder).FullName }
})
if (!$found.Count) { Write-Warning 'Порты не обнаружены. Укажите папку mods через -Path.' }
foreach ($folder in ($found | Sort-Object -Unique)) { Get-CarbonReport $folder }
