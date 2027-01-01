<p align="center"><img src="docs/media/banner.svg" width="100%" alt="Carbon VI"></p>

<p align="center">
  <a href="https://github.com/Kertadz/Carbon-VI/releases/latest">Download</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#documentation">Documentation</a> ·
  <a href="https://github.com/Kertadz/Carbon-VI/issues">Issues</a> ·
  <a href="README_RU.md">Русский</a>
</p>

Carbon VI brings Spotify and Yandex Music desktop controls to the in-game phone in GTA VI. See the track and cover art, control playback, and choose where the music plays.

**Carbon VI Light** supports Spotify, Yandex Music or both in **Light Duo**. Selecting the station resumes the desktop player and shows the track, artist and available cover. Leaving the station pauses playback. Light runs without the phone app or VISE. [Light installation guide](docs/INSTALL-LIGHT.md#english) · [Releases](https://github.com/Kertadz/Carbon-VI/releases)

**Choose one edition** — Spotify, Yandex or Duo. In the full Duo edition, select the service name above the cover to switch. Yandex Music support is experimental.

## Screenshots

<p><a href="docs/media/carbon-vi-spotify.png"><img src="docs/media/carbon-vi-spotify.png" width="100%" alt="Spotify playing on the in-game phone with cover art, volume and Radio mode selected"></a></p>

<table>
  <tr>
    <td align="center" width="50%"><a href="docs/media/carbon-vi-radio.png"><img src="docs/media/carbon-vi-radio.png" width="100%" alt="Carbon VI selected in the vehicle radio menu with the current cover, title and artist"></a><br><sub>Vehicle radio</sub></td>
    <td align="center" width="50%"><a href="docs/media/carbon-vi-yandex.png"><img src="docs/media/carbon-vi-yandex.png" width="100%" alt="Yandex Music waiting for the desktop player to start"></a><br><sub>Yandex Music · Waiting for the desktop app</sub></td>
  </tr>
  <tr>
    <td align="center" width="50%"><a href="docs/media/carbon-vi-phone.png"><img src="docs/media/carbon-vi-phone.png" width="100%" alt="Carbon VI icon selected on the phone home screen"></a><br><sub>Phone home screen</sub></td>
    <td align="center" width="50%"><a href="docs/media/carbon-vi-settings.png"><img src="docs/media/carbon-vi-settings.png" width="100%" alt="Carbon VI settings for the music source, playback, Glass theme and shortcuts"></a><br><sub>Settings</sub></td>
  </tr>
</table>

## Features

- Play, pause, skip, seek where supported, shuffle, and repeat.
- Choose **Radio** for the Carbon VI station in vehicles and in-game earbuds, or **Direct** for the selected app’s Windows output. Both options are at the bottom of the player.
- Both outputs sync with the accessible player volume slider and fall back to the Windows per-app mixer.
- Navigate with your keyboard, Xbox controller, or DualSense. The interface supports English and Russian.

## Suspect Classic · 1.4.1

Choose **Portable** for Phone Glass. If the icon is missing, open `mods/CarbonVI/Check-Suspect-VISE.cmd`. For **[LOCK]**, close the game and launcher and use `Start-Suspect-VISE.cmd` in the same folder. [Setup and test results](docs/INSTALL.md#suspect-classic)

[![Carbon VI Duo on the phone in Suspect Classic with PR 110](docs/media/suspect-classic-phone.png)](docs/media/suspect-classic-phone.png)

## Player controls

Use the **heart** beside Settings to add the current track to Spotify or Yandex Music. A filled heart means the app confirmed the like. **Settings → Appearance** offers Glass, AMOLED and Classic. Radio and Direct now reconnect to the desktop volume slider after a window change.

![Phone theme preview with sample tracks, from left to right — Glass, AMOLED, Classic](docs/media/phone-themes.png)

[Light downloads and shortcuts](https://github.com/Kertadz/Carbon-VI/releases/tag/v1.3.0)

## Compatibility

Requires Windows 11 x64, a compatible native ASI host for GTA VI Xbox 1.0.2.1, and the selected desktop app with a signed-in account. The full ZIP includes the VISE components used by the phone app.

Carbon VI works through Windows without Spicetify or changes to Spotify’s files. Compatibility with other ports depends on their ASI loader and VISE support.

## Documentation

- [Installation, updates, and troubleshooting](docs/INSTALL.md#english)
- [Build and release guide](docs/MAINTAINERS.md)

VODKA is the primary target. Suspect Classic and Native share one mods folder. [Check your layout](docs/INSTALL.md#english) before using other hosts.

Close the game, extract one Portable edition into **VODKA → Mods → Open mods folder**, and enable `CarbonVI.asi`. The phone, settings, logs and cache live in `mods/CarbonVI/`. If another VISE is already running the bundled phone skips startup.

## Controls

| Action | Keyboard | Xbox / DualSense |
| --- | --- | --- |
| Navigate | VODKA directional bindings | D-pad or left stick |
| Select | VODKA Select | A / Cross |
| Go back | VODKA Back | B / Circle |

Use left and right on the volume bar to adjust the selected player. Select the bar to mute or restore it. Assign optional keys under **Settings → Keyboard shortcuts**.

## Feedback

Have a question, found a bug or want to suggest a feature?

- Developer — [Kertadz](https://github.com/Kertadz)
- Telegram, preferred contact — [@kertadz](https://t.me/kertadz)
- [GitHub Issues](https://github.com/Kertadz/Carbon-VI/issues)

## License & Disclaimer

Carbon VI is an independent fan project under the [MIT License](LICENSE). See the [radio attribution](radio/NOTICE.md) and [third-party licenses](licenses) for bundled components. Carbon VI has no affiliation with Spotify, Yandex, Rockstar Games, or Take-Two Interactive.
