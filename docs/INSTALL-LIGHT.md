# Carbon VI Light

[English](#english) · [Русский](#русский)

## English

Light adds the **Carbon VI** station to your vehicle radio and in-game earbuds. Choose `Light-Duo.zip` for both apps, `Light-Yandex.zip` for Yandex Music or `Light.zip` for Spotify. No phone app or VISE is required.

1. Close the game. Extract one archive into the launcher's `mods` folder. Keep `CarbonVI-Light.toml` beside `CarbonVI-Light.asi`.
2. Enable native mods and `CarbonVI-Light.asi`. Disable other copies of this station, including `CarbonVI.asi`, `vi_radio.asi` and `yandex_radio.asi`.
3. Open the corresponding desktop app on this PC and queue a track. If Windows media controls show no track, play it once and pause it.
4. Tune to **Carbon VI** to resume. A manual pause holds until you tune in again. Changing stations, turning the radio off or leaving the car pauses the player after a short delay, unless your earbuds are still tuned in.

**Light Duo** follows the only playing desktop app. If both are playing, it keeps the current one. **Ctrl + Shift + P** selects the other app for 30 seconds. Set `auto_player = false` for manual selection only. While tuned in with the game focused, use **Ctrl + Shift + ← / →** for tracks and **Ctrl + Shift + ↑ / ↓** for radio volume in 5% steps. Set `hotkeys = false` to disable keyboard shortcuts.

Open `mods/CarbonVI-Light/Check-Carbon-VI.exe` for a read-only report or drop a custom mods directory onto it. The report is in Russian. `P02` means unsupported game build, `R01` a second radio mod, `A01` no desktop media session and `A02` audio recovery in progress. `V01–V03` indicate a volume recovery issue. Check the Windows app mixer.

The wheel shows the title and artist. The Carbon VI logo appears while cover art is unavailable. Set `album_art = false` for a permanent logo. To skip a track, hold **X** (Xbox) or **Square** (DualSense) and tap D-pad left or right while the game is focused. Set `controller_skip = false` to disable this shortcut. The supplied `radio_gain_db = 12.0` boosts the radio. Set it to `0.0` for the original level. Restart the game after editing settings.

The Windows output of the selected app is temporarily lowered while Light routes it through the radio and restored when you leave the station or exit the game. With a single-service build, to switch services close the game and replace CarbonVI-Light.asi with the file from the other archive. Light uses Windows 11 x64 and the GTA VI Xbox game build 1.0.2.1. On other ports, the same game build and a compatible native ASI loader are required. If the station or audio is missing, check `CarbonVI-Light.log` next to the ASI.

## Русский

Light добавляет станцию **Carbon VI** в автомобильное радио и игровые наушники. Выберите архив с окончанием `Light-Duo.zip` для обоих сервисов, `Light-Yandex.zip` для Яндекс Музыки или `Light.zip` для Spotify. Игровой телефон и VISE не требуются.

1. Закройте игру. Распакуйте один архив в папку `mods` вашего лаунчера. Оставьте `CarbonVI-Light.toml` рядом с `CarbonVI-Light.asi`.
2. Включите нативные моды и `CarbonVI-Light.asi`. Отключите другие версии этой станции, включая `CarbonVI.asi`, `vi_radio.asi` и `yandex_radio.asi`.
3. Откройте выбранное настольное приложение на этом ПК и выберите трек. Если Windows ещё не показывает его в панели управления музыкой, один раз запустите трек и поставьте на паузу.
4. Выберите **Carbon VI** для продолжения воспроизведения. Если поставить трек на паузу вручную, он останется на паузе до следующего выбора станции. При смене станции, выключении радио или выходе из машины плеер через короткую задержку встанет на паузу, если станция не играет в наушниках.

**Light Duo** выбирает единственное играющее приложение. Если играют оба, остаётся текущий сервис. **Ctrl + Shift + P** переключает сервис вручную на 30 секунд. Для постоянного ручного выбора укажите `auto_player = false`. Пока играет станция и окно игры активно, **Ctrl + Shift + ← / →** меняют трек, **Ctrl + Shift + ↑ / ↓** регулируют громкость радио с шагом 5%. Комбинации отключаются через `hotkeys = false`.

Откройте `mods/CarbonVI-Light/Check-Carbon-VI.exe` или перетащите на него нестандартную папку mods. Проверка только читает файлы. Код `P02` означает несовместимую сборку игры, `R01` — конфликт радиомодов, `A01` — отсутствие медиасеанса, `A02` — попытку вернуть звук. При `V01–V03` проверьте громкость приложения в микшере Windows.

В меню радио появятся название трека и исполнитель. Пока обложки нет, виден логотип Carbon VI. Чтобы оставить логотип постоянно, задайте `album_art = false`. Для смены трека удерживайте **X** на Xbox или **квадрат** на DualSense и нажмите влево или вправо на крестовине. Комбинация работает только в активном окне игры. Отключить её можно через `controller_skip = false`. В архиве задано усиление радио `radio_gain_db = 12.0`. Для исходной громкости укажите `0.0`. После изменения настроек перезапустите игру.

Пока играет станция, Light временно приглушает выход приложения в Windows, чтобы звук шёл через радио. При уходе со станции или выходе из игры громкость приложения восстанавливается. Чтобы сменить сервис в сборке для одного плеера, закройте игру и замените CarbonVI-Light.asi файлом из другого архива. Light рассчитан на Windows 11 x64 и сборку GTA VI Xbox 1.0.2.1. Для других портов нужна та же сборка игры и совместимый загрузчик ASI. Если станции или звука нет, проверьте `CarbonVI-Light.log` рядом с ASI.
