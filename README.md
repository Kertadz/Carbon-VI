<p align="center"><img src="scripts/carbon_vi/icon.png" width="104" alt="Carbon VI"></p>
<h1 align="center">Carbon VI</h1>
<p align="center">
  <a href="https://github.com/Kertadz/Carbon-VI/releases/tag/v1.0.0">Download v1.0.0</a> ·
  <a href="README_RU.md">Русский</a> ·
  <a href="https://github.com/Kertadz/Carbon-VI/issues">Report an issue</a>
</p>

Carbon VI brings Spotify Desktop controls to the in-game phone in GTA VI on VODKA. See the track and cover art, control playback, and choose where the music plays.

## Features

- Play, pause, skip, seek where supported, shuffle, and repeat.
- Choose **Radio** for the Carbon VI station in vehicles and in-game earbuds, or **Direct** for Spotify’s normal Windows output. Both options are at the bottom of the player.
- Adjust the in-game station volume from the phone. Direct uses the volume already set for Spotify in Windows.
- Navigate with your keyboard, Xbox controller, or DualSense. The interface supports English and Russian.

## Install with VODKA

Requires Windows 11 x64, VODKA with the GTA VI Xbox 1.0.2.1 build, and the Spotify desktop app with a signed-in account. The full ZIP includes the VISE components used by the phone app.

1. Download **Carbon-VI-v1.0.0-Windows-x64.zip** from the [release page](https://github.com/Kertadz/Carbon-VI/releases/tag/v1.0.0).
2. Close the game. In VODKA, open **Mods → Open mods folder** and copy in `CarbonVI.asi`, `CarbonVI.toml`, and the `CarbonVI` folder from the archive.
3. Refresh the mod list, enable native mods and Carbon VI, and launch the game. On a clean setup, restart once after the first launch so VODKA can load the phone components.
4. Open Spotify Desktop and select **Carbon VI** on the in-game phone, next to Settings. For radio playback, select the **Carbon VI** station in the radio wheel.

Carbon VI uses the Spotify desktop app through Windows. It works without Spicetify or changes to Spotify’s files. Compatibility with other ports depends on their ASI loader and VISE support. See the [installation and troubleshooting guide](docs/INSTALL.md#english).

## Controls

| Action | Keyboard | Xbox / DualSense |
| --- | --- | --- |
| Navigate | VODKA directional bindings | D-pad or left stick |
| Select | VODKA Select | A / Cross |
| Go back | VODKA Back | B / Circle |

Use left and right on the volume bar to adjust the station. Select the bar to mute or restore it. Under **Settings → Keyboard shortcuts**, you can assign a letter or digit to open the player, auto-tune a vehicle radio, toggle Direct, control playback, or mute the station. Shortcuts are unassigned by default.

## Credits and support

Developed by [Kertadz](https://github.com/Kertadz). Supported by [UltraVPN](https://UltraVPN.uk) for users in Russia.

For bug reports, include your VODKA version and the relevant section of the Carbon VI log. [GitHub Issues](https://github.com/Kertadz/Carbon-VI/issues)

Carbon VI is an independent fan project under the [MIT License](LICENSE). See the [radio attribution](radio/NOTICE.md) and [third-party licenses](licenses) for bundled components. Carbon VI has no affiliation with Spotify, Rockstar Games, or Take-Two Interactive.
