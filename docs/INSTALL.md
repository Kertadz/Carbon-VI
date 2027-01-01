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

### Suspect Classic

1. Select Classic in Suspect and open its Mods folder. Exit the game and launcher, including the tray icon. Back up your Carbon VI settings. When switching bundles, move the previous CarbonVI folder out of the active mods directory first.
2. Extract **one Portable** ZIP here. Keep `CarbonVI.asi` and the `CarbonVI` folder together. Disable Light, duplicate radio mods and other VISE installs. Portable uses Phone Glass. The VISE 1.2.1 edition may draw a panel beside the phone.
3. Try the normal shortcut first. If the icon is missing, run `mods/CarbonVI/Check-Suspect-VISE.cmd` and check the log timestamp. For **[LOCK]**, exit the game and launcher, then run `mods/CarbonVI/Start-Suspect-VISE.cmd`. If your launcher is off the desktop, drag `Suspect-Launcher.exe` onto that script.
4. Open Carbon VI from the phone icon. **[READY]** means registered, **[GLASS]** confirms a frame on the phone texture, and **[PANEL]** means screen overlay. To test audio, select Carbon VI in the radio wheel.

The launcher passes `--set SUSPECT_TTAS_SPINFIX=0` for one run. This disables several CPU optimizations and may lower FPS. Use the normal shortcut to restore defaults. Classic 3.2.1 accepted the flag in the launch plan. In-game verification used [PR #110](https://github.com/DKSus17/Suspect/pull/110) with Duo Portable. That patch preserves two optimizations and works without the script. Native is untested.

### Other ASI hosts

[Suspect's Mods guide](https://github.com/DKSus17/Suspect/blob/main/docs/INSTALLATION.md#mods) describes the shared directory for Classic and Native. Use the actual Mods folder in the selected data directory, normally `%LOCALAPPDATA%\Suspect\mods`. Extract one Portable ZIP there. Enable only the top-level CarbonVI.asi. A second VISE, an older radio or another Carbon VI edition can conflict. Keep version directories free of duplicates.

For another port use its existing x64 ASI directory. A read-only layout report is available with `./CarbonVI/check-port.ps1` from mods in PowerShell. Use `-Path` for a custom data root or exact mods folder, or `-Suspect` for the default. File checks cannot certify audio, input, or Phone Glass. Unknown builds have no radio support. To override input locally, place a compatible bindings.ini inside mods/CarbonVI.

### Tequila Native

Full editions request the original UI lock for VISE by setting `LARP_TTAS_SPINFIX=0` inside the game process. This can affect CPU performance. An explicit launcher value takes priority. To opt out, set `tequila_phone_compat = false` in `mods/CarbonVI/CarbonVI.toml`. Light leaves this setting alone.

After entering the game, check the latest session in `mods/CarbonVI/VISE/vise.log` for `phone=ready` and `Carbon VI: phone app registered`. Only one VISE runtime should be active.

### Official VISE 1.2.1 packages

The ZIP marked VISE-1.2.1 uses the official calibrated phone rectangle instead of the custom 3D Phone Glass extension. If the launcher cannot display the icon, press F8 to open the player and F8 to close it. Keep the included vise-menu.asi enabled for external HUD rendering with frame generation. Keep one VISE runtime active.

### Settings in 1.4.0

- Set `album_art = false` in `mods/CarbonVI/CarbonVI.toml` to keep the station logo. The default shows available cover art. Enable automatic player selection in Duo's playback settings.
- Open `mods/CarbonVI/Check-Carbon-VI.exe` to discover common installation paths and inspect the last launch. You can also drop a mods folder onto it. The report is in Russian. `P02` means unsupported build, `P03` phone unavailable, `R01` duplicate radio, `A01` missing desktop session and `A02` reconnecting audio. For `V01–V03` check your Windows app mixer.

- My music shows up to 15 recent songs per service in this session. The list is read-only. Use the heart beside Settings to add the current track to the selected service. From Play press Up twice, then Right twice in Duo or once in a single-service edition, and confirm. A filled heart means the app confirmed the like. “Sent to player” means the command was sent without confirmation. Open the desktop app window if no safe add control is available. The mod never stores a local favorites list.
- **Settings → Appearance** offers Glass, AMOLED with a black background and Classic with stereo keys and decorative level meters. Turning off animations freezes the meters.
- Playback has autoplay and a 15–90 minute timer. The timer pauses the selected service even with the phone closed, while the mod is running. Duo can follow a single recognized playing service. Manual selection overrides it for 30 seconds.
- Themes, animations, Direct permission and autoplay are stored per service. When available, the actual player volume wins. Detailed Carbon VI logging requires diagnostics = true. Rotation keeps one previous log at 512 KiB. VISE logs rotate on startup.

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

### Suspect Classic

1. Выберите Classic в Suspect и откройте папку модов. Закройте игру и лаунчер, включая значок в трее. Сохраните настройки Carbon VI. При смене комплекта сначала перенесите старую папку CarbonVI за пределы активной папки модов.
2. Распакуйте сюда **один архив Portable**. Файл `CarbonVI.asi` и папка `CarbonVI` должны лежать рядом. Отключите Light, дублирующие радиомоды и другие копии VISE. В Portable используется Phone Glass. Вариант VISE 1.2.1 может показать панель сбоку от телефона.
3. Сначала запустите игру обычным ярлыком. Если иконки нет, откройте `mods/CarbonVI/Check-Suspect-VISE.cmd` и проверьте время журнала. При **[LOCK]** закройте игру и лаунчер, затем запустите `mods/CarbonVI/Start-Suspect-VISE.cmd`. Если лаунчер лежит не на рабочем столе, перетащите на этот файл `Suspect-Launcher.exe`.
4. Откройте плеер с иконки в телефоне. **[READY]** означает регистрацию, **[GLASS]** подтверждает вывод кадра на текстуру телефона, **[PANEL]** означает отдельную панель. Для проверки звука выберите Carbon VI в меню радио.

Параметр лаунчера `--set SUSPECT_TTAS_SPINFIX=0` отключает несколько оптимизаций на один запуск и может снизить FPS. Чтобы вернуться к обычному режиму, используйте штатный ярлык. На Classic 3.2.1 проверили передачу параметра в плане запуска. В игре проверили Duo Portable со сборкой из [PR #110](https://github.com/DKSus17/Suspect/pull/110). Этот патч сохраняет две оптимизации и работает без скрипта. Вариант Native не проверяли.

### Другие порты

В [документации Suspect](https://github.com/DKSus17/Suspect/blob/main/docs/INSTALLATION.md#mods) указана общая папка для Classic и Native. Распакуйте одну сборку Portable в mods выбранного каталога данных, обычно `%LOCALAPPDATA%\Suspect\mods`. Включите только верхний CarbonVI.asi. Проверьте, нет ли второго VISE, старого Spotify Radio или копии мода внутри папок отдельных версий.

На других портах используйте штатную папку модов ASI x64. Для проверки запустите в PowerShell из папки mods команду `./CarbonVI/check-port.ps1`. Параметр `-Path` задаёт папку данных или точную папку mods, а `-Suspect` выбирает стандартный путь. Проверка только читает файлы. Звук и интерфейс проверяются отдельно в игре. Для собственных клавиш можно положить совместимый bindings.ini в mods/CarbonVI.

### Tequila Native

В полной версии Carbon VI задаёт `LARP_TTAS_SPINFIX=0` на время работы игры, чтобы VISE мог подключить приложение к телефону. Это может повлиять на нагрузку процессора. Явная настройка лаунчера имеет приоритет. Для отключения укажите `tequila_phone_compat = false` в `mods/CarbonVI/CarbonVI.toml`. Light эту настройку не меняет.

После загрузки игры в свежем логе `mods/CarbonVI/VISE/vise.log` проверьте строки `phone=ready` и `Carbon VI: phone app registered`. Одновременно должен работать только один экземпляр VISE.

### Комплекты с официальной VISE 1.2.1

В сборках с пометкой VISE-1.2.1 плеер рисуется в области экрана телефона, которую задаёт VISE. Эта область может не совпадать с наклоном 3D-модели. Если иконка недоступна, F8 открывает и закрывает отдельную панель плеера. При генерации кадров для показа плеера нужен вложенный компонент vise-menu.asi. Одновременно должен работать один экземпляр VISE.

### Настройки в 1.4.0

- Чтобы оставить логотип станции вместо обложки, задайте `album_art = false` в `mods/CarbonVI/CarbonVI.toml`. В полной Duo автовыбор плеера включается в настройках воспроизведения.
- Откройте `mods/CarbonVI/Check-Carbon-VI.exe` для поиска установок и проверки последнего запуска. Можно перетащить на него папку mods. Код `P02` означает несовместимую сборку, `P03` — недоступный телефон, `R01` — второй радиомод, `A01` — отсутствие медиасеанса, `A02` — попытку вернуть звук. При `V01–V03` проверьте микшер Windows.

- В «Моей музыке» доступны последние 15 треков каждого сервиса за сеанс. Историю можно просматривать. Сердечко рядом с настройками добавляет текущий трек в выбранный сервис. От кнопки воспроизведения нажмите дважды вверх, затем дважды вправо в Duo или один раз вправо в отдельной версии и подтвердите выбор. Заполненное сердце означает подтверждение плеера. «Запрос отправлен» означает, что подтверждения нет. Если кнопка недоступна, откройте окно приложения на ПК. Локальный список избранного не создаётся.
- В разделе **Настройки → Оформление** доступны Glass, AMOLED с чёрным фоном и Classic с клавишами стереосистемы и декоративными индикаторами. Индикаторы можно остановить, отключив анимации.
- В «Воспроизведении» есть автозапуск, таймер на 15–90 минут и автовыбор в Duo. Таймер ставит текущий плеер на паузу при закрытом телефоне, пока работает мод. Автовыбор срабатывает, когда играет один распознанный сервис. Выбор вручную имеет приоритет 30 секунд.
- Тема, анимации, разрешение прямого режима и автозапуск хранятся отдельно для каждого сервиса. При синхронизации приоритет у громкости в плеере. Для подробного журнала включите diagnostics = true. После 512 КиБ сохраняется одна предыдущая копия журнала. Журнал VISE проверяется при запуске.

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
