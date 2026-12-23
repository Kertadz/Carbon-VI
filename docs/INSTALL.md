# Carbon VI installation guide

[English](#english) | [Русский](#русский)

## English

### First install

1. Download the Windows x64 package from [Releases](https://github.com/Kertadz/Carbon-VI/releases).
2. Close GTA VI. In Vodka, open **Mods → Open mods folder**. Copy `CarbonVI.asi`, `CarbonVI.toml`, and the `CarbonVI` folder into that directory. Enable one copy of the mod in the launcher.
3. Refresh the list, enable native mods and `CarbonVI.asi`, and start the game. The full ZIP prepares VISE Phone Glass automatically on a clean VODKA setup. Restart the game once on first install.
4. Open Spotify Desktop and sign in. Select **Carbon VI** on the in-game phone. For car radio or earbuds, select **Carbon VI** in the station wheel.

Carbon VI reuses an existing VISE installation. If a custom loader or partial install conflicts with the included files, the radio log names the conflict. The bundled `CarbonVI/VISE-Phone-Glass.zip` includes the compatibility guide, source patch, and licenses.

The target configuration is Windows 11 x64, Vodka 0.9.0, and GTA VI Xbox game build 1.0.2.1. On other ports, the radio requires a native ASI loader and that game build. The phone additionally requires compatible VISE, Luau, and Phone Glass beside the runner. Compatibility with other ports is not guaranteed.

### Update an existing installation

Close the game, save a copy of your `CarbonVI.toml`, then update the mod files from the ZIP. Keep your phone data in `scripts/.data` and `scripts/carbon_vi`. If a stale plugin stays in use, close the game and move `plugins/carbon_vi.asi` outside the launcher as a backup. The next launch prepares the replacement.

### Spotify Desktop

Keep Spotify Desktop running and signed in. Choose tracks and playlists in Spotify. The phone displays the current cover and controls playback through Windows media controls.

If you used the optional extension in a previous Carbon VI release, see [Restore Spotify from an older Carbon VI backup](#restore-spotify-from-an-older-carbon-vi-backup).

### Controls and diagnostics

- Navigate with the VODKA directional bindings or the controller's D-pad or left stick. Use the VODKA Select key or A / Cross to select. The VODKA Back key or B / Circle goes back one screen.
- On the seek and volume bars, left and right adjust the value. Up and down move focus. The volume bar only adjusts Carbon VI audio in the game. Select the volume bar to mute or restore it.
- Assign shortcuts under **Settings → Keyboard shortcuts**. Press a letter or digit, or use **Choose from list**. Esc cancels keyboard capture. Vehicle tuning uses the game's radio control and requires a vehicle with a radio. Select Carbon VI in the radio wheel to use headphones.
- Switch between **Radio** and **Direct** at the bottom of the player. Direct uses Spotify Desktop’s Windows audio output. You can turn Direct off entirely under **Settings → Allow Direct**.
- If the tile is missing, verify VISE Phone Glass and read `vise.log`. If sound is missing, check the selected station and `CarbonVI.log`.
- If VODKA reports `nvwgf2umx.dll+0xb1722c`, check **System → Logs → Open Logs Folder**. Compare a launch with DLSS Frame Generation disabled. A matching crash address has been reported with driver 621.47.

Report issues to [Kertadz on Telegram](https://t.me/kertadz) or through [GitHub Issues](https://github.com/Kertadz/Carbon-VI/issues).

## Русский

### Первая установка

1. Скачайте пакет Windows x64 со страницы [Releases](https://github.com/Kertadz/Carbon-VI/releases).
2. Закройте GTA VI. В Vodka откройте **Моды → Открыть папку модов**. Скопируйте туда `CarbonVI.asi`, `CarbonVI.toml` и папку `CarbonVI`. В лаунчере включите одну копию мода.
3. Обновите список, включите нативные моды и `CarbonVI.asi`, затем запустите игру. При чистой установке VODKA мод сам подготовит VISE Phone Glass. После первой установки перезапустите игру один раз.
4. Откройте настольный Spotify и войдите в аккаунт. Выберите **Carbon VI** в игровом телефоне. Для радио или наушников выберите **Carbon VI** в колесе станций.

Carbon VI использует уже установленный VISE. Если файлы другого загрузчика или неполной установки конфликтуют с комплектом, журнал радио укажет файл. Вложенный `CarbonVI/VISE-Phone-Glass.zip` содержит инструкцию, исходный патч и лицензии.

Целевая конфигурация включает Windows 11 x64, Vodka 0.9.0 и игровую сборку GTA VI Xbox 1.0.2.1. На других портах радио требует нативного загрузчика ASI и той же сборки игры. Для телефона также нужны совместимые VISE, Luau и Phone Glass рядом с раннером. Совместимость с другими портами не гарантируется.

### Обновление установленного мода

Закройте игру, сохраните копию `CarbonVI.toml` и обновите файлы мода из ZIP. Данные телефона хранятся в `scripts/.data` и `scripts/carbon_vi`. Если продолжает загружаться старый плагин, закройте игру и переместите `plugins/carbon_vi.asi` за пределы лаунчера, сохранив его как резервную копию. При следующем запуске мод подготовит замену.

### Настольный Spotify

Оставьте Spotify запущенным и войдите в аккаунт. Треки и плейлисты выбираются в самом Spotify. Телефон показывает обложку текущего трека и управляет воспроизведением через медиакоманды Windows.

Если вы применяли дополнительное расширение в старой версии Carbon VI, см. [восстановление Spotify из резервной копии](#восстановление-spotify-из-старой-резервной-копии).

### Управление и диагностика

- Для навигации используйте назначенные в VODKA клавиши, крестовину или левый стик. Клавиша выбора VODKA или A / Cross подтверждает выбор. Клавиша возврата VODKA или B / Circle возвращает на предыдущий экран.
- На шкале перемотки и громкости направления влево и вправо меняют значение. Вверх и вниз переводят фокус между строками. Громкость регулируется только для Carbon VI в игре. Подтверждение на шкале выключает или возвращает звук.
- Горячие клавиши назначаются в **Настройки → Горячие клавиши**. Можно нажать букву или цифру либо выбрать из списка. Esc отменяет захват. Автовыбор станции требует машину с радио. Для наушников выберите Carbon VI в колесе радио.
- Переключайте **Радио** и **Напрямую** внизу плеера. В прямом режиме Spotify звучит через Windows. Этот режим можно отключить в пункте **Настройки → Разрешить прямой режим**.
- Если иконка отсутствует, проверьте VISE Phone Glass и `vise.log`. Если нет звука, проверьте выбранную станцию и `CarbonVI.log`.
- Если VODKA сообщает о сбое в `nvwgf2umx.dll+0xb1722c`, откройте **Система → Журналы → Открыть папку журналов** и сравните с запуском при выключенной генерации кадров DLSS. Такой же адрес сбоя встречался на драйвере 621.47.

Об ошибках можно сообщить [Kertadz в Telegram](https://t.me/kertadz) или через [GitHub Issues](https://github.com/Kertadz/Carbon-VI/issues).

## Restore Spotify from an older Carbon VI backup

These steps use the backup and Spicetify executable saved by an earlier Carbon VI release. Close Spotify, open that release’s installed `CarbonVI` folder in PowerShell 7.4 or newer, and run the [command below](#restore-command--команда-восстановления). Start Spotify normally when it finishes.

## Восстановление Spotify из старой резервной копии

Для этих шагов нужны резервная копия и исполняемый файл Spicetify, сохранённые старой версией Carbon VI. Закройте Spotify, откройте папку `CarbonVI` той версии в PowerShell 7.4 или новее и выполните [команду ниже](#restore-command--команда-восстановления). После завершения откройте Spotify обычным способом.

### Restore command · Команда восстановления

```powershell
$profileRoot = Join-Path $env:APPDATA 'CarbonVI'
Start-Process -FilePath (Resolve-Path './Spicetify/spicetify.exe').Path `
    -ArgumentList '--no-restart', 'restore' -Wait -NoNewWindow `
    -Environment @{
        APPDATA = $profileRoot
        SPICETIFY_CONFIG = Join-Path $profileRoot 'spicetify'
        SPICETIFY_STATE = $null
    }
```
