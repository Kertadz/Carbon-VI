# Carbon VI installation guide

[English](#english) | [Русский](#русский)

## English

### First install

1. Pick one full Windows x64 ZIP. Spotify and Yandex each use one desktop app. Duo includes both and defaults to Spotify. All three use the same file names and radio station.
2. Close the game. In **VODKA → Mods → Open mods folder**, extract both entries from one Portable ZIP directly into that directory. You should see `mods/CarbonVI.asi` and `mods/CarbonVI/`.
3. Enable native mods and `CarbonVI.asi` in VODKA. Leave the nested phone plugins in place. Start the game. The bundled VISE runs from `mods/CarbonVI/VISE/` on the first launch.
4. Open your desktop player, sign in and start a track once. In Duo, highlight the service name above the cover and confirm to switch. From Play, press Up twice, then confirm. The full list is in **Settings → Music service**. For car radio or earbuds, select **Carbon VI** in the station wheel.

Carbon VI keeps its configuration, logs, volume recovery and phone data inside `mods/CarbonVI/`. It does not install an XInput proxy or copy components to the launcher directory. Windows, the desktop players and VODKA manage their own files independently.

The target is Windows 11 x64 with VODKA 0.9.0 and GTA VI Xbox build 1.0.2.1. Other ports require a native ASI loader and the same game build. Compatibility is unverified.

### Update an existing installation

Close the game. Back up `mods/CarbonVI/CarbonVI.toml` and `mods/CarbonVI/VISE/scripts/.data/` before replacing the package. Older releases used `mods/CarbonVI.toml`. Transfer those preferences manually if needed. Old launcher files are left untouched. If another VISE is already loaded, the portable phone skips startup. Disable the older loader only if no other mod needs it. To remove a clean portable installation, close the game and remove just the two entries from step 2.

### Desktop players

Use Spotify Desktop or the [Yandex Music desktop app](https://music.yandex.ru/download/). Choose playlists in the desktop app. The phone uses the Windows media session. Yandex support is experimental. Browser tabs are unsupported. Check the Windows media panel if playback controls or artwork are missing. Seek, shuffle and repeat depend on the app. Duo remembers your choice in `CarbonVI/player.txt`. Only one service plays through Carbon VI at a time.

If you used the optional extension in a previous Carbon VI release, see [Restore Spotify from an older Carbon VI backup](#restore-spotify-from-an-older-carbon-vi-backup).

### Controls and diagnostics

- Navigate with the VODKA directional bindings or the controller's D-pad or left stick. Use the VODKA Select key or A / Cross to select. The VODKA Back key or B / Circle goes back one screen.
- On the seek and volume bars, left and right adjust the value. Up and down move focus. Both Radio and Direct use the selected app's volume slider. Confirm to mute or unmute. The app name indicates native volume sync through Windows accessibility. If unavailable, **App mixer** controls only that app in Windows. The master device volume is untouched.
- If the track is paused and **Press Play** appears, press Play once to start its audio session. A brief sound may come through Windows as the session opens. If Carbon VI cannot connect, it requests a pause. You can also start a track in the desktop app first.
- Assign shortcuts under **Settings → Keyboard shortcuts**. Press a letter or digit, or use **Choose from list**. Esc cancels keyboard capture. Vehicle tuning uses the game's radio control and requires a vehicle with a radio. Select Carbon VI in the radio wheel to use headphones.
- If Radio is selected but disconnected, confirm **Radio** again to retry vehicle tuning. The label between the timestamps shows the current audio state. The vinyl disc is a placeholder for missing artwork.
- Switch between **Radio** and **Direct** at the bottom of the player. Direct uses the selected player's Windows audio output. You can turn Direct off entirely under **Settings → Allow Direct**.
- For phone errors read `mods/CarbonVI/VISE/vise.log`. For startup conflicts and audio issues check `mods/CarbonVI/CarbonVI.log` and the selected station.
- If VODKA reports `nvwgf2umx.dll+0xb1722c`, check **System → Logs → Open Logs Folder**. Compare a launch with DLSS Frame Generation disabled. A matching crash address has been reported with driver 621.47.

Report issues to [Kertadz on Telegram](https://t.me/kertadz) or through [GitHub Issues](https://github.com/Kertadz/Carbon-VI/issues).

## Русский

### Первая установка

1. Выберите один полный ZIP для Windows x64. Сборки Spotify и Yandex работают с одним приложением. Duo поддерживает оба и по умолчанию выбирает Spotify. Файлы и радиостанция у всех трёх сборок общие.
2. Закройте игру. В **VODKA → Моды → Открыть папку модов** распакуйте один архив Portable прямо в открытую папку. Должны получиться `mods/CarbonVI.asi` и `mods/CarbonVI/`.
3. Включите нативные моды и `CarbonVI.asi` в VODKA. Вложенные плагины оставьте на месте. Запустите игру. VISE загружается из `mods/CarbonVI/VISE/` при первом запуске.
4. Запустите плеер на ПК, войдите в аккаунт и включите любой трек. В Duo выберите название сервиса над обложкой и подтвердите смену. С кнопки воспроизведения нажмите ↑ дважды и подтвердите. Список сервисов остался в **Настройки → Источник музыки**. Для радио или наушников выберите **Carbon VI** в колесе станций.

Carbon VI хранит настройки, журналы, данные восстановления громкости и кэш телефона в `mods/CarbonVI/`. Мод не устанавливает прокси XInput и не копирует файлы в корень VODKA. У Windows, лаунчера и настольных плееров остаются собственные файлы.

Целевая конфигурация включает Windows 11 x64, VODKA 0.9.0 и GTA VI Xbox 1.0.2.1. Для других портов нужен нативный загрузчик ASI и та же сборка игры. Совместимость с ними не проверена.

### Обновление установленного мода

Закройте игру. Перед заменой сборки сохраните копию настроек `mods/CarbonVI/CarbonVI.toml` и данных телефона `mods/CarbonVI/VISE/scripts/.data/`. Из старого `mods/CarbonVI.toml` при необходимости перенесите настройки вручную. Мод не удаляет файлы старых установок. Если другой VISE уже загружен, встроенный телефон пропустит запуск. Отключайте прежний загрузчик только после проверки, что он не нужен другим модам. Для удаления чистой установки Portable достаточно закрыть игру и удалить два элемента из шага 2.

### Плееры на ПК

Используйте Spotify Desktop или [настольную Яндекс Музыку](https://music.yandex.ru/download/). Поддержка Яндекс Музыки экспериментальная. Вкладки браузера не поддерживаются. Плейлисты выбираются в самом приложении. Если обложка или управление недоступны, проверьте, видит ли плеер системная панель мультимедиа Windows. Перемотка, перемешивание и повтор зависят от возможностей плеера. Duo запоминает выбор в `CarbonVI/player.txt`. Одновременно мод работает с одним сервисом.

Если вы применяли дополнительное расширение в старой версии Carbon VI, см. [восстановление Spotify из резервной копии](#восстановление-spotify-из-старой-резервной-копии).

### Управление и диагностика

- Для навигации используйте назначенные в VODKA клавиши, крестовину или левый стик. Клавиша выбора VODKA или A / Cross подтверждает выбор. Клавиша возврата VODKA или B / Circle возвращает на предыдущий экран.
- На шкале перемотки и громкости направления влево и вправо меняют значение. Вверх и вниз переводят фокус между строками. Подтверждение на шкале выключает или возвращает звук. В обоих режимах название сервиса над шкалой означает синхронизацию с его ползунком через специальные возможности Windows. Если он недоступен, «Микшер приложения» регулирует только этот плеер в Windows. Общая громкость устройства не меняется.
- Если трек на паузе и появилась подсказка «Нажми Play», нажмите воспроизведение один раз. При создании аудиосеанса можно ненадолго услышать обычный звук Windows. Если подключение не удалось, мод запрашивает паузу. Можно заранее запустить трек в самом плеере.
- Горячие клавиши назначаются в **Настройки → Горячие клавиши**. Можно нажать букву или цифру либо выбрать из списка. Esc отменяет захват. Автовыбор станции требует машину с радио. Для наушников выберите Carbon VI в колесе радио.
- Если выбрано «Радио», а звука нет, ещё раз подтвердите **Радио** для повторной настройки станции в машине. Состояние звука показано между отметками времени. Пластинка появляется, пока нет обложки.
- Переключайте **Радио** и **Напрямую** внизу плеера. В прямом режиме выбранное приложение звучит через Windows. Этот режим можно отключить в пункте **Настройки → Прямой режим**.
- Если пропала иконка, проверьте `mods/CarbonVI/VISE/vise.log`. При конфликте загрузчиков или проблемах со звуком проверьте `mods/CarbonVI/CarbonVI.log` и выбранную радиостанцию.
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
