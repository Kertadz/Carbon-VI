<p align="center"><img src="docs/media/banner.svg" width="100%" alt="Carbon VI"></p>

<p align="center">
  <a href="https://github.com/Kertadz/Carbon-VI/releases/latest">Download</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#documentation">Documentation</a> ·
  <a href="https://github.com/Kertadz/Carbon-VI/issues">Issues</a> ·
  <a href="README_RU.md">Русский</a>
</p>

Carbon VI brings Spotify Desktop controls to the in-game phone in GTA VI on VODKA. See the track and cover art, control playback, and choose where the music plays.

**Carbon VI Light** routes the sound already playing in Spotify Desktop to the Carbon VI station. It ships as a single ASI and runs without the phone app or VISE. Get the Light ZIP from [Releases](https://github.com/Kertadz/Carbon-VI/releases/tag/v1.0.0) and follow the [Light installation guide](docs/INSTALL-LIGHT.md#english).

## Screenshots

<p><a href="docs/media/carbon-vi-player.jpg"><img src="docs/media/carbon-vi-player.jpg" width="100%" alt="Carbon VI player with album art and playback controls on the in-game phone"></a></p>

<table>
  <tr>
    <td align="center" width="50%"><a href="docs/media/carbon-vi-settings.jpg"><img src="docs/media/carbon-vi-settings.jpg" width="100%" alt="Language and animation settings"></a><br><sub>Settings</sub></td>
    <td align="center" width="50%"><a href="docs/media/carbon-vi-shortcuts.jpg"><img src="docs/media/carbon-vi-shortcuts.jpg" width="100%" alt="Assignable keyboard shortcuts"></a><br><sub>Keyboard shortcuts</sub></td>
  </tr>
  <tr>
    <td align="center" colspan="2"><a href="docs/media/carbon-vi-phone.jpg"><img src="docs/media/carbon-vi-phone.jpg" width="50%" alt="Carbon VI icon selected on the phone home screen"></a><br><sub>Carbon VI on the phone home screen</sub></td>
  </tr>
</table>

## Features

- Play, pause, skip, seek where supported, shuffle, and repeat.
- Choose **Radio** for the Carbon VI station in vehicles and in-game earbuds, or **Direct** for Spotify’s normal Windows output. Both options are at the bottom of the player.
- Adjust the in-game station volume from the phone. Direct uses the volume already set for Spotify in Windows.
- Navigate with your keyboard, Xbox controller, or DualSense. The interface supports English and Russian.

## Compatibility

Requires Windows 11 x64, VODKA with the GTA VI Xbox 1.0.2.1 build, and the Spotify desktop app with a signed-in account. The full ZIP includes the VISE components used by the phone app.

Carbon VI works through Windows without Spicetify or changes to Spotify’s files. Compatibility with other ports depends on their ASI loader and VISE support.

## Documentation

- [Installation, updates, and troubleshooting](docs/INSTALL.md#english)
- [Build and release guide](docs/MAINTAINERS.md)

Close the game, extract the full Windows x64 ZIP into **VODKA → Mods → Open mods folder**, and enable Carbon VI. On a clean setup, restart once after the first launch to load the phone components.

## Controls

| Action | Keyboard | Xbox / DualSense |
| --- | --- | --- |
| Navigate | VODKA directional bindings | D-pad or left stick |
| Select | VODKA Select | A / Cross |
| Go back | VODKA Back | B / Circle |

Use left and right on the volume bar to adjust the station. Select the bar to mute or restore it. Assign optional keys under **Settings → Keyboard shortcuts**.

## Feedback

Have a question, found a bug or want to suggest a feature?

- Developer — [Kertadz](https://github.com/Kertadz)
- Telegram, preferred contact — [@kertadz](https://t.me/kertadz)
- [GitHub Issues](https://github.com/Kertadz/Carbon-VI/issues)

## Project Sponsor

<p align="center">
  <a href="https://UltraVPN.uk"><img src="docs/media/ultravpn.png" width="64" height="64" alt="UltraVPN"></a><br>
  Carbon VI is supported by UltraVPN, an independent project intended exclusively for users in Russia.<br>
  <a href="https://UltraVPN.uk">Website</a> · <a href="https://ultraprovpnbot.t.me">Telegram</a>
</p>

## License & Disclaimer

Carbon VI is an independent fan project under the [MIT License](LICENSE). See the [radio attribution](radio/NOTICE.md) and [third-party licenses](licenses) for bundled components. Carbon VI has no affiliation with Spotify, Rockstar Games, or Take-Two Interactive.
