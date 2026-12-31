# Build, release, and repository settings

## Build the Windows x64 archive

Run the build from the repository root using PowerShell 7 and Rust 1.100.1 for Windows x64.

```powershell
./package.ps1 -ViseBundle 'C:/path/to/VISE-Phone-Glass.zip'
```

Use `CarbonVI/VISE-Phone-Glass.zip` from the original v1.0.0 full archive. The build verifies its SHA-256 and stages runtime files in `CarbonVI/VISE/`. It omits the XInput proxy and preserves notices and source patches in `CarbonVI/licenses/VISE-Phone-Glass/`. The ASI calls `vise_core_bootstrap` with an absolute runtime directory. Builds without `-ViseBundle` are Core builds for developers and require those same Phone Glass files and stock configuration inside the mod. A global VISE installation cannot supply them.

To build with the network disabled:

```powershell
./package.ps1 -Offline -ViseBundle 'C:/path/to/VISE-Phone-Glass.zip'
```

Offline builds require cached Cargo dependencies. By default, the archives and `SHA256SUMS.txt` are written to `dist`. The binary archive includes the bilingual installation guide. The source archive includes the bilingual README, license notices, and release notes.

The build tests and packages Spotify, Yandex and Duo separately. The single-service builds use the `spotify-only` and `yandex-only` features of the radio crate. Duo is the default with neither feature enabled. All three share one phone plugin. The build also packages Spotify Light with `light`, Yandex Light with `light,yandex-only` and Light Duo with `light-duo`, each with a separate SHA-256 checksum. To build all three Light editions without compiling the phone plugin or supplying the VISE bundle, run `./package.ps1 -LightOnly`.

## GitHub About

**Description**

> Spotify integration for the GTA VI in-game smartphone on PC, designed for Vodka Port.

**Topics**

`gta6` · `gtavi` · `spotify` · `vodka-port` · `carbon-vi` · `modding` · `gaming` · `music-player` · `vice-city`

## Release checklist

1. Use `RELEASE_NOTES.md` as the bilingual release description.
2. Select **This is a pre-release** while Carbon VI is in alpha.
3. Attach the full and Light Windows x64 ZIPs, the source ZIP, and `SHA256SUMS.txt`.
4. Verify the archive name and hashes, then review the release draft before publication.

## Official VISE 1.2.1

Pass the untouched [VISE Runner Bundle for Windows x64](https://github.com/letilav0/VISE/releases/tag/v1.2.1) to `-ViseBundle` to build the screen_rect edition. This path also needs Node.js with node:zlib crc32. The script validates the release SHA-256, copies the core, profiles, Luau runtime, libraries and notices, and generates sRGB textures. The legacy Phone Glass bundle still produces the original linear textures. Do not mix the two packages. The F8 fallback is available on screen_rect hosts only.
