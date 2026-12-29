<p align="center"><img src="docs/media/banner.svg" width="100%" alt="Carbon VI"></p>

<p align="center">
  <a href="https://github.com/Kertadz/Carbon-VI/releases/latest">Download</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#documentation">Documentation</a> ·
  <a href="https://github.com/Kertadz/Carbon-VI/issues">Issues</a> ·
  <a href="README_RU.md">Русский</a>
</p>

Carbon VI brings Spotify and Yandex Music desktop controls to the in-game phone in GTA VI. See the track and cover art, control playback, and choose where the music plays.

**Carbon VI Light** routes the sound already playing in Spotify Desktop to the Carbon VI station. It ships as a single ASI and runs without the phone app or VISE. Get the Light ZIP from [Releases](https://github.com/Kertadz/Carbon-VI/releases/tag/v1.2.0) and follow the [Light installation guide](docs/INSTALL-LIGHT.md#english).

**Choose one edition** — Spotify, Yandex or Duo. In Duo, select the service name above the cover to switch. Yandex Music support is experimental.

## Screenshots

![Spotify, Yandex Music and the Duo service selector](docs/media/phone-preview.png)

The preview uses sample tracks without cover art. The in-game screenshots below show the previous interface.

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
- Choose **Radio** for the Carbon VI station in vehicles and in-game earbuds, or **Direct** for the selected app’s Windows output. Both options are at the bottom of the player.
- Both outputs sync with the accessible player volume slider and fall back to the Windows per-app mixer.
- Navigate with your keyboard, Xbox controller, or DualSense. The interface supports English and Russian.

## New in 1.2.0

Glass, AMOLED and Classic themes, recent tracks, a sleep timer and optional autoplay are in Settings. Duo can follow the only playing desktop service. Switching to Direct preserves a paused track.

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

## Contributors

- [Kertadz](https://github.com/Kertadz) — project author and maintainer.
- [OpenAI Codex](https://openai.com/codex/) — implementation, testing, and documentation.

## License & Disclaimer

Carbon VI is an independent fan project under the [MIT License](LICENSE). See the [radio attribution](radio/NOTICE.md) and [third-party licenses](licenses) for bundled components. Carbon VI has no affiliation with Spotify, Yandex, Rockstar Games, or Take-Two Interactive.
