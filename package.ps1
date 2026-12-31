param(
    [string]$Artifacts = "$PSScriptRoot/dist",
    [string]$ViseBundle,
    [switch]$Offline,
    [switch]$LightOnly,
    [switch]$FullOnly
)
$ErrorActionPreference = 'Stop'
if ($FullOnly -and $LightOnly) { throw 'Choose either FullOnly or LightOnly' }
if ($ViseBundle -and !$LightOnly) { $ViseBundle = (Resolve-Path -LiteralPath $ViseBundle).Path }
Set-Location $PSScriptRoot
$Artifacts = [IO.Path]::GetFullPath($Artifacts, $PSScriptRoot)
$version = (Get-Content -LiteralPath 'Cargo.toml' | Select-String '^version = "([^"]+)"$').Matches.Groups[1].Value
if (!$version) { throw 'Carbon VI version missing in Cargo.toml' }
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $PSScriptRoot 'target' }
$env:CARGO_TARGET_DIR = [IO.Path]::GetFullPath($target)
if ($Offline) { $env:CARGO_NET_OFFLINE='true' }
$staging=Join-Path $env:CARGO_TARGET_DIR ('radio-packages-'+[guid]::NewGuid().ToString('N'))
$release=Join-Path $env:CARGO_TARGET_DIR 'release'
New-Item -ItemType Directory -Force $Artifacts | Out-Null
cargo test --manifest-path radio/asi/Cargo.toml --locked --bin Check-Carbon-VI | Out-Host
if ($LASTEXITCODE) { throw 'Port checker tests failed' }
cargo build --manifest-path radio/asi/Cargo.toml --locked --release --bin Check-Carbon-VI | Out-Host
if ($LASTEXITCODE) { throw 'Port checker build failed' }
$checker = Join-Path $release 'Check-Carbon-VI.exe'

$lightServices = if (!$FullOnly) { "Spotify", "Yandex", "Duo" }
$lightChecksum = foreach ($lightService in $lightServices) {
    $lightFeatures = switch ($lightService) {
        "Yandex" { "light,yandex-only" }
        "Duo" { "light-duo" }
        default { "light" }
    }
    cargo test --manifest-path radio/asi/Cargo.toml --locked --lib --features $lightFeatures | Out-Host
    if ($LASTEXITCODE) { throw "Light $lightService tests failed" }
    cargo build --manifest-path radio/asi/Cargo.toml --locked --release --lib --features $lightFeatures | Out-Host
    if ($LASTEXITCODE) { throw "Light $lightService build failed" }
    $lightStage = Join-Path $staging "light-$lightService"
    $lightData = Join-Path $lightStage 'CarbonVI-Light'
    New-Item -ItemType Directory -Force (Join-Path $lightData 'radio') | Out-Null
    Copy-Item -LiteralPath (Join-Path $release 'carbon_radio.dll') -Destination (Join-Path $lightStage 'CarbonVI-Light.asi')
    Copy-Item -LiteralPath 'CarbonVI-Light.toml' -Destination $lightStage
    Copy-Item -LiteralPath 'docs/INSTALL-LIGHT.md','LICENSE' -Destination $lightData
    New-Item -ItemType Directory -Force (Join-Path $lightData 'licenses') | Out-Null
    Copy-Item -LiteralPath 'licenses/Radio-dependencies.txt','licenses/windows-sys-MIT.txt','licenses/LimPack.txt','licenses/c4k3ss.txt' -Destination (Join-Path $lightData 'licenses')
    Copy-Item -LiteralPath 'radio/NOTICE.md','radio/LICENSE' -Destination (Join-Path $lightData 'radio')
    Copy-Item -LiteralPath 'tools/check-port.ps1',$checker -Destination $lightData
    Set-Content -LiteralPath "$lightData/edition.txt" -Value "Carbon VI $version Light $lightService" -Encoding ascii
    $suffix = if ($lightService -eq 'Spotify') { '' } else { "-$lightService" }
    $lightName = "Carbon-VI-v$version-Windows-x64-Light$suffix.zip"
    $lightZip = Join-Path $Artifacts $lightName
    Compress-Archive -Path "$lightStage/*" -DestinationPath $lightZip -Force
    $lightHash = (Get-FileHash -LiteralPath $lightZip -Algorithm SHA256).Hash.ToLowerInvariant()
    "$lightHash  $lightName" | Set-Content -LiteralPath "$lightZip.sha256" -Encoding ascii
    "$lightHash  $lightName"
}
if ($LightOnly) { return }

if ($ViseBundle) {
    $digest=(Get-FileHash -LiteralPath $ViseBundle).Hash
    $stock=$digest -eq 'b874dc72a866b4664751e998f58dc87a9cf3fdd95afe233f6984e1f7f20348aa'
    if (!$stock -and $digest -ne '0eaf0a7413d546b18dd31c8d89dbbf1aaeac02984e3ae8bdbc88538f84c0d513') {
        throw 'VISE bundle checksum mismatch'
    }
    $viseStage = Join-Path $staging 'VISE'
    Expand-Archive -LiteralPath $ViseBundle -DestinationPath $viseStage
    $runner = Join-Path $viseStage 'runner-files'
    if ($stock) {
        $runner = Join-Path $viseStage 'VISE-Runner-Bundle-1.2.1-windows-x64'
        $screenArt = New-Item -ItemType Directory -Path (Join-Path $staging 'screen-art')
        node tools/make-glass.mjs $screenArt.FullName
        if ($LASTEXITCODE) {throw 'Screen texture generation failed'}
    }
    foreach ($file in 'vise_core.dll','vise.ini','plugins/vise-luau.asi','scripts/lib/game_ui.luau','profiles/1.0.2.1.json','profiles/natives.1.0.2.1.json') {
        if (!(Test-Path -LiteralPath (Join-Path $runner $file) -PathType Leaf)) {throw "Missing VISE file $file"}
    }
}
cargo build --lib --release --locked
if ($LASTEXITCODE) {throw 'Phone build failed'}
$phone = Join-Path $release 'carbon_vi.dll'
$hashes = foreach ($edition in 'Spotify','Yandex','Duo') {
    $features = switch ($edition) {
        'Spotify' { '--features'; 'spotify-only' }
        'Yandex' { '--features'; 'yandex-only' }
    }
    $featureArgs = @($features | Where-Object { $_ })
    cargo test --manifest-path radio/asi/Cargo.toml --locked --lib @featureArgs -- --skip live | Out-Host
    if ($LASTEXITCODE) {throw "$edition radio tests failed"}
    cargo build --manifest-path radio/asi/Cargo.toml --locked --release --lib @featureArgs | Out-Host
    if ($LASTEXITCODE) {throw "$edition build failed"}
    $base=Join-Path $staging $edition
    $data=Join-Path $base 'CarbonVI'
    New-Item -ItemType Directory -Force $data | Out-Null
    Copy-Item -LiteralPath (Join-Path $release 'carbon_radio.dll') -Destination (Join-Path $base 'CarbonVI.asi')
    Copy-Item -LiteralPath 'CarbonVI.toml' -Destination $data
    Copy-Item -LiteralPath 'docs/INSTALL.md','tools/check-port.ps1',$checker,'CHANGELOG.md','LICENSE','licenses' -Destination $data -Recurse
    New-Item -ItemType Directory -Force (Join-Path $data 'radio') | Out-Null
    Copy-Item -LiteralPath 'radio/NOTICE.md','radio/LICENSE' -Destination (Join-Path $data 'radio')
    Set-Content -LiteralPath (Join-Path $data 'player.enabled') -Encoding ASCII -Value "Carbon VI $version $edition"
    $runtime = Join-Path $data 'VISE'
    $plugins = Join-Path $runtime 'plugins'
    $scripts = Join-Path $runtime 'scripts'
    $assets = Join-Path $scripts 'carbon_vi'
    New-Item -ItemType Directory -Force $plugins,$assets | Out-Null
    Copy-Item -LiteralPath $phone -Destination (Join-Path $plugins 'carbon_vi.asi')
    Copy-Item -LiteralPath 'scripts/carbon_vi.luau' -Destination $scripts
    Copy-Item -LiteralPath 'scripts/carbon_vi/icon.png','scripts/carbon_vi/carbon-phone.ttf','scripts/carbon_vi/carbon-phone-bold.ttf' -Destination $assets
    Copy-Item -Path 'scripts/carbon_vi/lucide-*.png','scripts/carbon_vi/glass-*.png' -Destination $assets
    Copy-Item -LiteralPath 'scripts/carbon_vi/heart.png','scripts/carbon_vi/liked.png' -Destination $assets
    if ($ViseBundle) {
        # The ASI calls the public bootstrap API. Never ship the runner's XInput proxy.
        foreach ($item in 'vise_core.dll','profiles') {
            Copy-Item -LiteralPath (Join-Path $runner $item) -Destination $runtime -Recurse
        }
        Copy-Item -LiteralPath (Join-Path $runner 'plugins/vise-luau.asi') -Destination $plugins
        Copy-Item -LiteralPath (Join-Path $runner 'scripts/lib') -Destination $scripts -Recurse
        if ($stock) {
            foreach ($tool in 'Start-Suspect-VISE.cmd','Check-Suspect-VISE.cmd') {
                $contents = [IO.File]::ReadAllText((Join-Path $PSScriptRoot "tools/$tool"))
                [IO.File]::WriteAllText((Join-Path $data $tool), ($contents -replace "\r?\n","`r`n"), [Text.UTF8Encoding]::new($false))
            }
            # VISE Menu is the external HUD renderer in frame-generation mode.
            Copy-Item -LiteralPath "$runner/plugins/vise-menu.asi" -Destination $plugins
            Copy-Item -LiteralPath "$runner/plugins/locales" -Destination $plugins -Recurse
            # Same minimal local configuration validated by the portable ASI.
            $ini = @('[vise]','tick_hz = 60','log_level = info','enable_luau_watch = true','enable_overlay = true')
            Set-Content -LiteralPath "$runtime/vise.ini" -Encoding ASCII -Value $ini
            Copy-Item -Path "$($screenArt.FullName)/glass-*.png" -Destination $assets -Force
            $notices = Join-Path $data 'licenses/VISE-1.2.1'
            New-Item -ItemType Directory -Force $notices | Out-Null
            Copy-Item -LiteralPath "$runner/licenses/VISE.txt","$runner/licenses/Luau.txt" -Destination $notices
        } else {
            Copy-Item -LiteralPath "$runner/vise.ini" -Destination $runtime
            $notices = Join-Path $data 'licenses/VISE-Phone-Glass'
            New-Item -ItemType Directory -Force $notices | Out-Null
            foreach ($item in 'licenses','source','README.md') {
                Copy-Item -LiteralPath (Join-Path $viseStage $item) -Destination $notices -Recurse
            }
        }
    }
    $name=if ($stock) { "Carbon-VI-v$version-$edition-VISE-1.2.1-Windows-x64.zip" } elseif ($ViseBundle) { "Carbon-VI-v$version-$edition-Portable-Windows-x64.zip" } else { "Carbon-VI-v$version-$edition-Windows-x64-Core.zip" }
    $zip=Join-Path $Artifacts $name
    Compress-Archive -Path "$base/*" -DestinationPath $zip -Force
    $h=(Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
    "$h  $name"
}
$sourceName = "Carbon-VI-v$version-Source.zip"
$sourceZip = Join-Path $Artifacts $sourceName
$stageSource = Join-Path $staging 'source'
$sourceEntries = @('.github','.gitignore','.mailmap','.portwatch','docs','licenses','radio','scripts','src','tests','tools',
    'CarbonVI.toml','CarbonVI-Light.toml','Cargo.toml','Cargo.lock','CHANGELOG.md','LICENSE','package.ps1',
    'README.md','README_RU.md','RELEASE_NOTES.md')
foreach ($entry in $sourceEntries) {
    $item = Get-Item -LiteralPath $entry -Force
    $files = if ($item.PSIsContainer) { Get-ChildItem -LiteralPath $entry -Recurse -File -Force } else { $item }
    foreach ($file in $files) {
        $relative = [IO.Path]::GetRelativePath($PSScriptRoot, $file.FullName)
        if ($relative -match '(^|[\\/])(target|Clients|fonts|covers|thumbnails|\.git)([\\/]|$)' -or
            $file.Name -match '(\.(key|log|previous|part|tmp|enabled|carbon-backup|exe|dll|asi|library\.json)$)|^smtc_(session|yandex)\.txt$') {
            continue
        }
        $dest = Join-Path $stageSource $relative
        New-Item -ItemType Directory -Force (Split-Path -Parent $dest) | Out-Null
        Copy-Item -LiteralPath $file.FullName -Destination $dest
    }
}
if (Test-Path -LiteralPath $sourceZip) { Remove-Item -LiteralPath $sourceZip }
Add-Type -AssemblyName System.IO.Compression.FileSystem
[IO.Compression.ZipFile]::CreateFromDirectory($stageSource, $sourceZip)
$sourceHash = (Get-FileHash -LiteralPath $sourceZip -Algorithm SHA256).Hash.ToLowerInvariant()
@($hashes; $lightChecksum; "$sourceHash  $sourceName") | Where-Object { $_ } | Set-Content -LiteralPath (Join-Path $Artifacts 'SHA256SUMS.txt') -Encoding ascii
