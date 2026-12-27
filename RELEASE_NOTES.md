## Русский

**Carbon VI 1.1.0** добавляет Яндекс Музыку, интерфейс Liquid Glass и общий регулятор громкости для режимов «Радио» и «Напрямую».

### Выберите одну сборку для Windows x64

| Сборка | Возможности |
| --- | --- |
| [Duo](https://github.com/Kertadz/Carbon-VI/releases/download/v1.1.0/Carbon-VI-v1.1.0-Duo-Portable-Windows-x64.zip) | Spotify и Яндекс Музыка. Выберите название сервиса над обложкой, чтобы переключиться. |
| [Spotify](https://github.com/Kertadz/Carbon-VI/releases/download/v1.1.0/Carbon-VI-v1.1.0-Spotify-Portable-Windows-x64.zip) | Полный плеер только для Spotify Desktop. |
| [Яндекс Музыка](https://github.com/Kertadz/Carbon-VI/releases/download/v1.1.0/Carbon-VI-v1.1.0-Yandex-Portable-Windows-x64.zip) | Полный плеер для настольной Яндекс Музыки. Поддержка экспериментальная. |
| [Light](https://github.com/Kertadz/Carbon-VI/releases/download/v1.1.0/Carbon-VI-v1.1.0-Windows-x64-Light.zip) | Радио для уже запущенного Spotify без телефона и VISE. |

### Что изменилось

- Телефон показывает состояние подключения. Если на паузе появилось «Нажми Play», нажмите воспроизведение один раз. При создании аудиосеанса возможен короткий звук через Windows.
- Громкость синхронизируется с ползунком плеера, если он доступен через Windows. Иначе используется микшер этого приложения.
- Обложка обновляется, даже когда Windows передаёт её позже названия трека. Исправлена обработка горячих клавиш при закрытом телефоне.
- В полных сборках компоненты телефона, кэш и журналы остаются внутри `mods/CarbonVI/`. Файлы старых установок не удаляются.

Перед обновлением закройте игру и сохраните настройки. Распакуйте одну сборку Portable в **VODKA → Моды → Открыть папку модов** и включите `CarbonVI.asi`. Если уже запущен другой VISE, встроенный телефон пропустит запуск.

[Установка и диагностика](https://github.com/Kertadz/Carbon-VI/blob/v1.1.0/docs/INSTALL.md#русский) · [Инструкция для Light](https://github.com/Kertadz/Carbon-VI/blob/v1.1.0/docs/INSTALL-LIGHT.md#русский)

![Интерфейс Liquid Glass на тестовых данных](https://raw.githubusercontent.com/Kertadz/Carbon-VI/v1.1.0/docs/media/phone-preview.png)

## English

**Carbon VI 1.1.0** adds Yandex Music, a Liquid Glass phone interface and one volume control for Radio and Direct.

Choose one Windows x64 package from the table above. **Duo** switches between Spotify and Yandex Music from the service name above the cover. **Spotify** and **Yandex** each support one desktop app. Yandex Music support is experimental. **Light** routes Spotify Desktop audio without the phone or VISE.

- Press Play to start a paused player that has no audio session yet. You may briefly hear desktop audio during startup.
- Both output modes sync with the accessible player slider, with the Windows per-app mixer as a fallback.
- Artwork refreshes when Windows delivers it late. Shortcuts work with the phone closed.
- The full portable editions keep the phone, cache and logs in `mods/CarbonVI/`. Earlier installation files are left untouched.

Close the game and back up your settings. Extract one Portable ZIP into **VODKA → Mods → Open mods folder** and enable `CarbonVI.asi`. The built-in phone skips startup if a separate VISE runtime is already loaded.

[Installation and troubleshooting](https://github.com/Kertadz/Carbon-VI/blob/v1.1.0/docs/INSTALL.md#english) · [Light guide](https://github.com/Kertadz/Carbon-VI/blob/v1.1.0/docs/INSTALL-LIGHT.md#english) · [SHA-256](https://github.com/Kertadz/Carbon-VI/releases/download/v1.1.0/SHA256SUMS.txt)

[GitHub Issues](https://github.com/Kertadz/Carbon-VI/issues) · [Telegram @kertadz](https://t.me/kertadz)

При поддержке [UltraVPN](https://UltraVPN.uk) для пользователей из России. [Telegram спонсора](https://ultraprovpnbot.t.me)
