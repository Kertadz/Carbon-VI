<p align="center"><img src="docs/media/banner.svg" width="100%" alt="Carbon VI"></p>

<p align="center">
  <a href="https://github.com/Kertadz/Carbon-VI/releases/latest">Скачать</a> ·
  <a href="#скриншоты">Скриншоты</a> ·
  <a href="#документация">Документация</a> ·
  <a href="#обратная-связь">Обратная связь</a> ·
  <a href="README.md">English</a>
</p>

Carbon VI добавляет управление Spotify и Яндекс Музыкой в игровой телефон GTA VI на VODKA. В телефоне можно посмотреть название и обложку трека, управлять воспроизведением и выбрать выход звука.

**Carbon VI Light** выводит звук уже запущенного Spotify на станцию Carbon VI. Для установки нужен один ASI, без приложения в игровом телефоне и VISE. ZIP доступен на [странице релиза](https://github.com/Kertadz/Carbon-VI/releases/tag/v1.1.0). [Инструкция для Light](docs/INSTALL-LIGHT.md#русский)

**Выберите одну сборку** — Spotify, Yandex или Duo. В Duo выберите название сервиса над обложкой, чтобы сменить плеер. Поддержка Яндекс Музыки экспериментальная.

## Скриншоты

![Превью плееров Spotify и Яндекс Музыки и выбора сервиса в Duo](docs/media/phone-preview.png)

На превью показаны тестовые треки без обложек. Игровые скриншоты ниже показывают предыдущую версию интерфейса.

<p><a href="docs/media/carbon-vi-player.jpg"><img src="docs/media/carbon-vi-player.jpg" width="100%" alt="Плеер Carbon VI с обложкой и управлением воспроизведением в игровом телефоне"></a></p>

<table>
  <tr>
    <td align="center" width="50%"><a href="docs/media/carbon-vi-settings.jpg"><img src="docs/media/carbon-vi-settings.jpg" width="100%" alt="Настройки языка и анимаций"></a><br><sub>Настройки</sub></td>
    <td align="center" width="50%"><a href="docs/media/carbon-vi-shortcuts.jpg"><img src="docs/media/carbon-vi-shortcuts.jpg" width="100%" alt="Назначаемые горячие клавиши"></a><br><sub>Горячие клавиши</sub></td>
  </tr>
  <tr>
    <td align="center" colspan="2"><a href="docs/media/carbon-vi-phone.jpg"><img src="docs/media/carbon-vi-phone.jpg" width="50%" alt="Иконка Carbon VI выбрана на главном экране телефона"></a><br><sub>Carbon VI на главном экране телефона</sub></td>
  </tr>
</table>

## Возможности

- Пауза, переключение треков, перемотка для поддерживаемых треков, перемешивание и повтор.
- **Радио** для станции Carbon VI в машине и игровых наушниках. **Напрямую** для обычного звука плеера через Windows. Обе кнопки находятся внизу плеера.
- В обоих режимах телефон синхронизируется с ползунком плеера, если он доступен через Windows. Запасной вариант — микшер выбранного приложения.
- Управление с клавиатуры, Xbox и DualSense. Интерфейс на русском и английском.

## Совместимость

Нужны Windows 11 x64, VODKA со сборкой GTA VI Xbox 1.0.2.1 и настольное приложение выбранного сервиса с выполненным входом. В полном ZIP есть компоненты VISE для игрового телефона.

Мод работает через Windows без Spicetify и изменения файлов Spotify. Совместимость с другими портами зависит от их загрузчика ASI и поддержки VISE.

## Документация

- [Установка, обновление и диагностика](docs/INSTALL.md#русский)
- [Руководство по сборке и выпуску](docs/MAINTAINERS.md)

Закройте игру, распакуйте одну сборку Portable в **VODKA → Моды → Открыть папку модов** и включите `CarbonVI.asi`. Все компоненты телефона, настройки, журналы и кэш хранятся в `mods/CarbonVI/`. Уже запущенный сторонний VISE блокирует запуск встроенного телефона.

## Управление

| Действие | Клавиатура | Xbox / DualSense |
| --- | --- | --- |
| Навигация | Клавиши направлений VODKA | Крестовина или левый стик |
| Выбрать | Клавиша выбора VODKA | A / Cross |
| Назад | Клавиша возврата VODKA | B / Circle |

На шкале громкости стрелки меняют громкость плеера, а подтверждение выключает или возвращает звук. Клавиши можно назначить в разделе **Настройки → Горячие клавиши**.

## Обратная связь

Нашли ошибку, появились вопросы или предложения?

- Разработчик — [Kertadz](https://github.com/Kertadz)
- Telegram, основной способ связи — [@kertadz](https://t.me/kertadz)
- [GitHub Issues](https://github.com/Kertadz/Carbon-VI/issues)

## Спонсор проекта

<p align="center">
  <a href="https://UltraVPN.uk"><img src="docs/media/ultravpn.png" width="64" height="64" alt="UltraVPN"></a><br>
  Carbon VI развивается при поддержке UltraVPN — независимого проекта, ориентированного исключительно на пользователей из России.<br>
  <a href="https://UltraVPN.uk">Сайт</a> · <a href="https://ultraprovpnbot.t.me">Telegram</a>
</p>

## Лицензия и статус проекта

Carbon VI — независимый фанатский проект под лицензией [MIT](LICENSE). Сведения о компонентах проекта находятся в [уведомлении о радио](radio/NOTICE.md) и [лицензиях сторонних компонентов](licenses). Carbon VI не связан со Spotify, Яндексом, Rockstar Games или Take-Two Interactive.
