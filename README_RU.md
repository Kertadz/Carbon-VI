<p align="center"><img src="docs/media/banner.svg" width="100%" alt="Carbon VI"></p>

<p align="center">
  <a href="https://github.com/Kertadz/Carbon-VI/releases/latest">Скачать</a> ·
  <a href="#скриншоты">Скриншоты</a> ·
  <a href="#документация">Документация</a> ·
  <a href="#обратная-связь">Обратная связь</a> ·
  <a href="README.md">English</a>
</p>

Carbon VI добавляет управление Spotify и Яндекс Музыкой в игровой телефон GTA VI. В телефоне можно посмотреть название и обложку трека, управлять воспроизведением и выбрать выход звука.

**Carbon VI Light** доступен для Spotify, Яндекс Музыки и сразу двух сервисов в **Light Duo**. При выборе станции плеер возобновляет трек, а в меню радио появляются название, исполнитель и обложка, если она доступна. При уходе со станции музыка встаёт на паузу. Игровой телефон и VISE не нужны. [Инструкция для Light](docs/INSTALL-LIGHT.md#русский) · [Релизы](https://github.com/Kertadz/Carbon-VI/releases)

**Выберите одну сборку** — Spotify, Yandex или Duo. В полной версии Duo выберите название сервиса над обложкой, чтобы сменить плеер. Поддержка Яндекс Музыки экспериментальная.

## Скриншоты

<p><a href="docs/media/carbon-vi-spotify.png"><img src="docs/media/carbon-vi-spotify.png" width="100%" alt="Воспроизведение Spotify на игровом телефоне с обложкой и регулировкой громкости в режиме «Радио»"></a></p>

<table>
  <tr>
    <td align="center" width="50%"><a href="docs/media/carbon-vi-radio.png"><img src="docs/media/carbon-vi-radio.png" width="100%" alt="Станция Carbon VI в меню авторадио с обложкой, названием трека и исполнителем"></a><br><sub>Радио в машине</sub></td>
    <td align="center" width="50%"><a href="docs/media/carbon-vi-yandex.png"><img src="docs/media/carbon-vi-yandex.png" width="100%" alt="Яндекс Музыка ожидает запуска приложения на ПК"></a><br><sub>Яндекс Музыка · Ожидание плеера</sub></td>
  </tr>
  <tr>
    <td align="center" width="50%"><a href="docs/media/carbon-vi-phone.png"><img src="docs/media/carbon-vi-phone.png" width="100%" alt="Значок Carbon VI на главном экране игрового телефона"></a><br><sub>Главный экран телефона</sub></td>
    <td align="center" width="50%"><a href="docs/media/carbon-vi-settings.png"><img src="docs/media/carbon-vi-settings.png" width="100%" alt="Настройки Carbon VI с выбором источника музыки, воспроизведения, темы Glass и горячих клавиш"></a><br><sub>Настройки</sub></td>
  </tr>
</table>

## Возможности

- Пауза, переключение треков, перемотка для поддерживаемых треков, перемешивание и повтор.
- **Радио** для станции Carbon VI в машине и игровых наушниках. **Напрямую** для обычного звука плеера через Windows. Обе кнопки находятся внизу плеера.
- В обоих режимах телефон синхронизируется с ползунком плеера, если он доступен через Windows. Запасной вариант — микшер выбранного приложения.
- Управление с клавиатуры, Xbox и DualSense. Интерфейс на русском и английском.

## Suspect Classic · 1.4.1

Для вывода на экран телефона выберите **Portable** с Phone Glass. Если иконки нет, откройте `mods/CarbonVI/Check-Suspect-VISE.cmd`. При **[LOCK]** закройте игру и лаунчер, затем запустите `Start-Suspect-VISE.cmd` из той же папки. [Установка и результаты проверки](docs/INSTALL.md#suspect-classic-1)

[![Carbon VI Duo на телефоне в Suspect Classic с патчем PR 110](docs/media/suspect-classic-phone.png)](docs/media/suspect-classic-phone.png)

## Управление плеером

**Сердечко** рядом с настройками добавляет текущий трек в Spotify или Яндекс Музыку. Оно заполняется после подтверждения плеера. В разделе **Настройки → Оформление** доступны Glass, AMOLED и Classic. В режимах «Радио» и «Напрямую» мод повторно находит ползунок громкости после обновления окна приложения.

![Превью тем с тестовыми треками, слева направо — Glass, AMOLED, Classic](docs/media/phone-themes.png)

[Скачать Light и посмотреть горячие клавиши](https://github.com/Kertadz/Carbon-VI/releases/tag/v1.3.0)

## Совместимость

Нужны Windows 11 x64, совместимый загрузчик ASI для сборки GTA VI Xbox 1.0.2.1 и настольное приложение выбранного сервиса с выполненным входом. В полном ZIP есть компоненты VISE для игрового телефона.

Мод работает через Windows без Spicetify и изменения файлов Spotify. Основная конфигурация — VODKA. Для Suspect Classic и Native предусмотрена общая папка модов. На других портах проверяйте поддержку ASI и VISE. [Проверка установки](docs/INSTALL.md#русский).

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

## Лицензия и статус проекта

Carbon VI — независимый фанатский проект под лицензией [MIT](LICENSE). Сведения о компонентах проекта находятся в [уведомлении о радио](radio/NOTICE.md) и [лицензиях сторонних компонентов](licenses). Carbon VI не связан со Spotify, Яндексом, Rockstar Games или Take-Two Interactive.
