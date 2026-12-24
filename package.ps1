param(
    [string]$Artifacts = "$PSScriptRoot/dist",
    [string]$ViseBundle,
    [switch]$Offline,
    [switch]$LightOnly
)
$ErrorActionPreference = 'Stop'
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

cargo build --manifest-path radio/asi/Cargo.toml --locked --release --lib --features light
if ($LASTEXITCODE) { throw 'Light build failed' }
$lightStage = Join-Path $staging 'light'
$lightData = Join-Path $lightStage 'CarbonVI-Light'
New-Item -ItemType Directory -Force (Join-Path $lightData 'radio') | Out-Null
Copy-Item -LiteralPath (Join-Path $release 'carbon_radio.dll') -Destination (Join-Path $lightStage 'CarbonVI-Light.asi')
Copy-Item -LiteralPath 'docs/INSTALL-LIGHT.md','LICENSE' -Destination $lightData
New-Item -ItemType Directory -Force (Join-Path $lightData 'licenses') | Out-Null
Copy-Item -LiteralPath 'licenses/Radio-dependencies.txt','licenses/windows-sys-MIT.txt','licenses/LimPack.txt','licenses/c4k3ss.txt' -Destination (Join-Path $lightData 'licenses')
Copy-Item -LiteralPath 'radio/NOTICE.md','radio/LICENSE' -Destination (Join-Path $lightData 'radio')
$lightName = "Carbon-VI-v$version-Windows-x64-Light.zip"
$lightZip = Join-Path $Artifacts $lightName
Compress-Archive -Path "$lightStage/*" -DestinationPath $lightZip -Force
$lightHash = (Get-FileHash -LiteralPath $lightZip -Algorithm SHA256).Hash.ToLowerInvariant()
$lightChecksum = "$lightHash  $lightName"
$lightChecksum | Set-Content -LiteralPath "$lightZip.sha256" -Encoding ascii
if ($LightOnly) { return }

if ($ViseBundle) {
    if ((Get-FileHash -LiteralPath $ViseBundle).Hash -ne '0eaf0a7413d546b18dd31c8d89dbbf1aaeac02984e3ae8bdbc88538f84c0d513') {
        throw 'VISE bundle checksum mismatch'
    }
    $viseStage = Join-Path $staging 'VISE'
    Expand-Archive -LiteralPath $ViseBundle -DestinationPath $viseStage
    $env:CARBON_VISE_RUNNER = Join-Path $viseStage 'runner-files'
} else {
    Remove-Item Env:CARBON_VISE_RUNNER -ErrorAction SilentlyContinue
}
cargo build --lib --release --locked
if ($LASTEXITCODE) {throw 'Phone build failed'}
$env:CARBON_PHONE=Join-Path $env:CARGO_TARGET_DIR 'release/carbon_vi.dll'
cargo test --manifest-path radio/asi/Cargo.toml --locked --lib -- --skip live
if ($LASTEXITCODE) {throw 'Radio tests failed'}
cargo build --manifest-path radio/asi/Cargo.toml --locked --release --lib
if ($LASTEXITCODE) {throw 'Radio build failed'}
$hashes = & {
    $base=Join-Path $staging "Spotify"
    $data=Join-Path $base 'CarbonVI'
    New-Item -ItemType Directory -Force $data | Out-Null
    Copy-Item -LiteralPath (Join-Path $release 'carbon_radio.dll') -Destination (Join-Path $base 'CarbonVI.asi')
    Copy-Item -LiteralPath 'CarbonVI.toml' -Destination $base
    Copy-Item -LiteralPath 'docs/INSTALL.md','CHANGELOG.md','LICENSE','licenses' -Destination $data -Recurse
    New-Item -ItemType Directory -Force (Join-Path $data 'radio') | Out-Null
    Copy-Item -LiteralPath 'radio/NOTICE.md','radio/LICENSE' -Destination (Join-Path $data 'radio')
    Set-Content -LiteralPath (Join-Path $data 'spotify.enabled') -Encoding ASCII -Value "Carbon VI $version"
    if ($ViseBundle) {
        Copy-Item -LiteralPath $ViseBundle -Destination (Join-Path $data 'VISE-Phone-Glass.zip')
    }
    $name=if ($ViseBundle) { "Carbon-VI-v$version-Windows-x64.zip" } else { "Carbon-VI-v$version-Windows-x64-Core.zip" }
    $zip=Join-Path $Artifacts $name
    Compress-Archive -Path "$base/*" -DestinationPath $zip -Force
    $h=(Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
    "$h  $name"
}
$sourceName = "Carbon-VI-v$version-Source.zip"
$sourceZip = Join-Path $Artifacts $sourceName
$stageSource = Join-Path $staging 'source'
$sourceEntries = @('.github','.gitignore','docs','licenses','radio','scripts','src','tests','tools',
    'CarbonVI.toml','Cargo.toml','Cargo.lock','CHANGELOG.md','LICENSE','package.ps1',
    'README.md','README_RU.md','RELEASE_NOTES.md')
foreach ($entry in $sourceEntries) {
    $item = Get-Item -LiteralPath $entry -Force
    $files = if ($item.PSIsContainer) { Get-ChildItem -LiteralPath $entry -Recurse -File -Force } else { $item }
    foreach ($file in $files) {
        $relative = [IO.Path]::GetRelativePath($PSScriptRoot, $file.FullName)
        if ($relative -match '(^|[\\/])(target|Clients|fonts|covers|thumbnails|\.git)([\\/]|$)' -or
            $file.Name -match '(\.(key|log|previous|part|tmp|enabled|carbon-backup|exe|dll|asi|library\.json)$)|^smtc_session\.txt$') {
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
(@($hashes) + $lightChecksum + "$sourceHash  $sourceName") | Set-Content -LiteralPath (Join-Path $Artifacts 'SHA256SUMS.txt') -Encoding ascii
