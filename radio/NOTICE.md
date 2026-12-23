# Carbon VI radio • v0.2.0

This is a derivative of the radio distributed with LimPack1/Spotify-app-mod-GTVI, commit eb422ebaf719027b26f4c02da63c5d7ffff66a14. It includes a new Carbon VI station name and icon, activation through the native VODKA loader, a VISE phone companion, one selected desktop source, per-service volume recovery and a new phone control interface. The upstream self-updater and optional research features are excluded. This edition uses CarbonVI.toml. The historical notes below describe upstream changes and file names only.

Copyright (c) 2026 Carbon VI contributors, MIT. See the license files for LimPack and c4k3ss.

The vehicle tuning shortcut uses station-request layout and build markers from [Radio Wheel](https://github.com/qub3d2/gta6-radio-wheel) by qub3d2, MIT. See `LICENSE`.

## Upstream vi_radio notice

*(Français plus bas.)*

This folder is a modified copy of [c4k3ss/GTA-VI-Spotify-Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio)
(commit `59c79203`, MIT, Copyright (c) 2026 c4k3ss — see `LICENSE`). It plays the Spotify app through a radio
station of the game (station name **Spotify**), built as `vi_radio.asi`.

Changes (LimPack, 2026, MIT), marked `spotify_phone patch` in `asi/src/link.rs`:

1. Spotify is only started when the player tunes in (car radio, earbuds). Before, it was restarted every 0.5 s,
   which undid a pause asked from the phone.
2. New export `vi_spotify_routed`: 1 when Spotify's sound goes through the game. The phone app uses it to never
   start music on the PC's speakers.

`vi_radio.toml` ships with `auto_update = off`. **Keep it**: without it, vi_radio's own updater downloads the
original version from c4k3ss's GitHub releases, which replaces this one (and the phone's pause stops working).

Build: `cd asi`, `cargo build --release` (rustc 1.100.1, pinned by `rust-toolchain.toml`) →
`asi\target\release\vi_radio.dll`, renamed `vi_radio.asi`.

---

# vi_radio — modifié

Copie modifiée de [c4k3ss/GTA-VI-Spotify-Radio](https://github.com/c4k3ss/GTA-VI-Spotify-Radio) (commit `59c79203`,
licence MIT, Copyright (c) 2026 c4k3ss, voir `LICENSE`).

Changements (LimPack, 2026, MIT) : Spotify n'est lancé qu'au branchement (radio, écouteurs) ; export
`vi_spotify_routed`. `vi_radio.toml` est livré avec
`auto_update = off` : **ne le supprime pas**, sinon vi_radio se remet tout seul à la version d'origine.
