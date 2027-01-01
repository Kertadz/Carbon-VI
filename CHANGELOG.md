# Carbon VI 1.4.1 — Suspect Classic

- All full editions now include a one-run Classic launcher override and phone diagnostics. Portable draws on the phone with Phone Glass. In-game testing used Duo Portable and Suspect PR #110. The stock Classic 3.2.1 launch plan accepted the override. Light remains at 1.3.0.
- В полных версиях появился запуск с настройкой совместимости для Classic на одну сессию. Диагностика различает конфликт phone.lock, регистрацию, панель VISE и отрисовку на телефоне. В игре проверена Duo Portable с PR #110. На штатном Classic 3.2.1 проверена передача настройки лаунчером. Light остаётся на 1.3.0.

# Carbon VI 1.4.0

Full editions add a heart to the player, distinguish confirmed favorites from pending requests, refresh the AMOLED and Classic themes and reacquire desktop volume controls after a window change. Stale mixer replies are discarded. Light remains on 1.3.0.

В полных версиях появилось сердечко на главном экране. Мод отличает подтверждённое добавление в избранное от отправленного запроса. Обновлены темы AMOLED и Classic. При смене окна плеера мод повторно находит ползунок громкости и пропускает устаревшие ответы микшера. Light остаётся на версии 1.3.0.

# Carbon VI 1.3.0

Light Duo adds automatic player selection, manual switching and keyboard controls. Light retries missed pause requests and delayed covers. All editions check for known conflicting radios and game compatibility, retry stalled capture and protect volume recovery after a crash. Check-Carbon-VI finds installations and explains the last launch. Full editions include an optional Tequila phone compatibility setting.

Light Duo выбирает активный плеер и поддерживает ручное переключение. В Light появились горячие клавиши, повтор паузы и загрузка запоздавших обложек. Все версии проверяют совместимость игры и конфликты с известными радиомодами, повторяют захват звука и сохраняют громкость на случай вылета. Check-Carbon-VI находит установки и объясняет ошибки запуска. В полной версии добавлена настройка совместимости телефона с Tequila.

# Carbon VI 1.2.0

Carbon VI 1.2.0 adds bounded radio reconnection, desktop volume read-back, background artwork decoding, three themes and a sleep timer. Switching to Direct preserves a paused track. Duo can follow the only playing desktop service. Suspect support covers its shared mods layout. In-game verification is pending.

Carbon VI 1.2.0 повторно подключает радио при потере аудиопакетов, проверяет громкость в приложении и загружает обложки в фоне. Появились три темы и таймер сна. «Напрямую» сохраняет паузу, а Duo может следовать за активным плеером. Для Suspect поддержана общая папка модов. Проверка в игре ещё нужна.

# Carbon VI 1.1.0 — Liquid Glass & Volume Sync

- Spotify, Yandex and Duo now share volume controls in Radio and Direct. The phone reads the desktop slider first and falls back to the per-app mixer. A manual Play can start a paused player that has no audio session yet.
- В Spotify, Yandex и Duo шкала громкости работает в «Радио» и «Напрямую». Если ползунок приложения недоступен, используется микшер этого приложения в Windows. Кнопка воспроизведения запускает плеер с паузы, когда аудиосеанс ещё не создан.

## Duo — Liquid Glass

- Select the service above the cover to switch. Select Radio again to retry a disconnected station. Playback retries rejected starts up to twice and respects a manual pause.
- Refresh delayed Windows artwork, cache by image content, and keep up to 100 images. Pre-rendered glass panels keep shading out of the frame loop.

## Русский

- Переключайте сервис кнопкой над обложкой. Повторный выбор «Радио» запрашивает настройку станции при отсутствии подключения. При отказе плеера мод повторяет запуск до двух раз и сохраняет ручную паузу.
- Обложки обновляются при запоздалом ответе Windows. Кэш хранит до 100 изображений и различает их по содержимому. Стеклянные панели отрисованы заранее.

## Spotify, Yandex Music & Duo

- Portable editions load Phone Glass directly from `mods/CarbonVI/VISE/`. All Carbon VI data stays inside the mod folder. No first-run installer or XInput proxy is required.
- Install one full edition. Duo switches desktop players under Settings → Music service and remembers the last selection.
- Updated the phone layout, album art, focus indicators and player colors. Yandex Music support uses the Windows media session and is experimental.

## Русский

- В сборках Portable телефон запускается из `mods/CarbonVI/VISE/`. Все данные Carbon VI остаются в папке мода. Установщик и прокси XInput больше не нужны.
- Установите одну из трёх полных сборок. В Duo можно сменить плеер в разделе «Настройки → Источник музыки». Мод запоминает выбор.
- Обновлены экран плеера, обложки и подсветка кнопок. Поддержка Яндекс Музыки через медиасессию Windows пока экспериментальная.

## Full edition fixes in 1.1.0

- Radio now pauses Spotify after the station stops, even if Spotify was already playing before tuning in. Returning to the station within five seconds or selecting Direct cancels the pending pause.
- With the phone closed, shortcuts respond immediately after closing and use VISE as a fallback. Duplicate input events are filtered. Play/Pause can pause a live Spotify session outside the station.
- Rapid seek inputs now add up while Spotify updates its timeline.
- A missing timeline during a skip no longer brings back the previous track's cover.
- A brief metadata gap now preserves the paused state and playback modes.
- Native Esc and controller Back cancel shortcut capture. The timeout hint clears when retrying or choosing a key from the list.

## Русский

- Когда станция перестаёт звучать, режим «Радио» ставит Spotify на паузу, даже если музыка играла до выбора станции. Возврат на станцию в течение пяти секунд или выбор «Напрямую» отменяет паузу.
- Горячие клавиши работают сразу после закрытия плеера. Добавлена резервная обработка через VISE с защитой от двойного срабатывания. Поставить Spotify на паузу можно и вне станции.
- При быстрой перемотке плеер учитывает каждое нажатие, пока Spotify обновляет позицию.
- При переключении трека старая обложка больше не появляется из-за временного отсутствия таймера.
- При кратковременной потере данных Spotify плеер сохраняет индикацию паузы, повтора и перемешивания.
- Назначение клавиши можно отменить через Esc или кнопку возврата на геймпаде. Подсказка об истечении времени исчезает при повторной попытке или выборе из списка.

# Carbon VI 1.0.0

- Choose Radio or Direct at the bottom of the phone player. Direct uses Spotify Desktop’s Windows audio output.
- Added a separate keyboard shortcut for Direct. The vehicle radio shortcut requests Carbon VI through the game’s station selector.
- Updated the phone tile to a circular green metallic icon.

## Русский

- Выбор между «Радио» и «Напрямую» перенесён вниз экрана плеера. Прямой режим использует звук Spotify через Windows.
- Добавлена отдельная горячая клавиша для прямого режима. Автонастройка радио в машине использует выбор станции в игре.
- Иконка в игровом телефоне стала круглой и зелёной, с металлическим ободком.

# Carbon VI 0.7.6 Alpha

- The in-game phone tile uses the round gunmetal logo with transparent edges.

## Русский

- На главном экране игрового телефона появилась круглая металлическая иконка с прозрачным фоном.

# Carbon VI 0.7.5 Alpha

- Converted the sRGB phone palette and album art to linear color for the Phone Glass render path.
- Reuse the active phone surface while its views are still valid, reducing descriptor changes in VISE.

## Русский

- Цвета интерфейса и обложки переводятся из sRGB в линейный RGB для 3D-экрана телефона.
- Мод сохраняет активную поверхность телефона, пока она используется, и реже меняет привязку текстуры в VISE.

# Carbon VI 0.7.4 Alpha

- Changed the phone background to #122031 and the Play/Pause button to #1DB954.
- The volume slider and mute shortcut adjust Carbon VI in-game audio.
- Kept regular controller navigation. Keyboard shortcuts cover the phone, vehicle station, playback, track changes, and mute.

## Русский

- Фон телефона теперь #122031, кнопка Play/Pause — #1DB954.
- Шкала громкости и горячая клавиша регулируют звук Carbon VI в игре.
- Сохранена навигация геймпадом. На клавиатуре можно назначить открытие плеера, включение станции в машине, паузу, смену трека и выключение звука.

# Carbon VI 0.7.3 Alpha

- Restored the original Carbon VI icon and added a darker violet player gradient. The station is available from the game's radio wheel.
- Improved stock keyboard navigation and hotkey capture. The desktop volume slider now confirms changes independently of track metadata, with an in-game volume fallback.
- The full Windows ZIP prepares Phone Glass on a clean VODKA install. Extract into the launcher mods folder, enable the ASI, then restart once after the first launch.

## Русский

- Возвращена самая первая иконка Carbon VI. У плеера тёмно-фиолетовый фон, станция доступна в игровом колесе радио.
- Исправлена обработка клавиатуры и захват горячих клавиш. Шкала проверяет изменения в Spotify независимо от данных трека, при сбое регулирует громкость в игре.
- Полный ZIP готовит компоненты телефона при чистой установке VODKA. Распакуйте архив в папку модов, включите ASI и перезапустите игру после первого запуска.

# Carbon VI 0.7.2 Alpha

- Added shuffle and three repeat states, refreshed the player icons with Lucide, and gave the Carbon VI badge a brushed-metal finish.
- The volume bar can control Spotify Desktop's accessible slider. Navigation follows VODKA's bindings and supports the D-pad and left stick.

## Русский

- Добавлены перемешивание и три состояния повтора. Иконки взяты из Lucide, логотип Carbon VI получил металлическую отделку.
- Шкала громкости может управлять ползунком настольного Spotify. Навигация использует привязки VODKA, крестовину и левый стик.

# Carbon VI 0.7.1 Alpha

- Reworked the phone player around the cover and track information, with a cover-derived background, borderless controls, and bold Cyrillic and Latin titles.
- Updated settings and shortcut assignment to use compact rows, clear selection marks, and keyboard and controller focus indicators.
- The radio action on the player opens the existing station wheel after the in-game phone is put away.

## Русский

- Переработан экран плеера с крупной обложкой, фоном в её цвете, кнопками без рамок и жирными заголовками на кириллице и латинице.
- Настройки и назначение кнопок используют компактные строки и хорошо заметные состояния выбора и фокуса.
- Кнопка радио на экране плеера открывает штатное колесо станций, когда персонаж убирает телефон.

# Carbon VI 0.7.0 Alpha

- Redesigned the in-game player and settings. Covers fade in on track changes, long titles scroll once, and controller focus moves between controls with a short transition.
- Press the volume control to mute or restore the current radio level. Assign optional play/pause and track shortcuts in Settings.
- Use Spotify's Windows mixer level as an optional input to the game-radio gain. Carbon VI uses the Spotify level captured when routing starts.

## Русский

- Обновлены плеер и настройки игрового телефона. Обложка плавно появляется при смене трека, длинное название прокручивается один раз, а рамка выбора движется между кнопками.
- Нажатие на шкалу громкости выключает и возвращает звук. В настройках можно назначить клавиши и кнопки для паузы и смены трека.
- Игровое радио может учитывать уровень Spotify в микшере Windows на момент включения станции. Связь можно выключить в настройках.

# Carbon VI 0.6.9 Alpha

- Open straight to the player with cover art, play/pause, previous and next track, seeking, and radio volume.
- Play through the Carbon VI station in vehicles and earbuds. Removed Direct, the Spotify catalog, and playlist editing.

## Русский

- Carbon VI открывается сразу на экране плеера с обложкой, паузой, переключением треков, перемоткой и громкостью радио.
- Звук идёт через станцию Carbon VI в машине и игровых наушниках. Убраны режим «Напрямую», каталог Spotify и редактирование плейлистов.

# Carbon VI 0.6.8 Alpha

- Keep recently opened Spotify lists visible while they refresh. Preserve the selected track if the list changes order.
- Keep play, pause, and shuffle independent of cover downloads and catalog reads whenever Windows media controls are available.
- Stop background catalog navigation when the game loses focus.

## Русский

- Недавно открытые списки Spotify остаются видимыми при обновлении. Если треки поменялись местами, фокус остаётся на выбранном треке.
- Воспроизведение, пауза и случайный порядок работают независимо от загрузки обложек и списков, когда доступны медиакоманды Windows.
- Фоновая навигация Spotify останавливается, если игра теряет фокус.

# Carbon VI 0.6.7 Alpha

- Wait for Spotify Home and playlist pages to load in the background. Retry navigation when Spotify takes longer to switch screens.
- Read recommendation cards and playlist tracks from the main content area so the queue and sidebar do not interfere.

## Русский

- Carbon VI дожидается загрузки главной страницы и плейлистов Spotify в фоне. Если переход задерживается, мод повторяет команду.
- Подборки и треки считываются из основной области Spotify. Боковая медиатека и очередь не подменяют открытый список.

# Carbon VI 0.6.6 Alpha

- Added Direct playback through the Windows output used by Spotify. Radio and Direct have separate volume controls. Direct and its shortcut can be disabled together in Settings.
- Spotify catalog requests keep the game as the active window. Carbon VI preserves each in-game tab’s position and cancels outdated navigation requests.
- Improvements are available with standard Spotify Desktop.

## Русский

- Добавлен режим «Напрямую» через выход звука Spotify в Windows. Громкость радио и прямого режима регулируется отдельно. Прямой режим и его горячую клавишу можно полностью выключить.
- Запросы к Spotify выполняются в фоне. Игровые вкладки сохраняют позицию, а устаревшие запросы отменяются при переходе между экранами.
- Для работы используется обычный настольный Spotify.

# Carbon VI 0.6.5 Alpha

Carbon VI now works directly with Spotify Desktop through Windows. Open the desktop client and sign in to use the in-game phone. This build removes the bundled Spotify patch tool and its setup screen.

- Browse playlist cards from the client’s Home, Your Library, search, Liked Songs, and the queue.
- Use track actions exposed by the client, including playback and playlist and queue controls. Available actions depend on the client version, account, and playlist permissions.
- Keep existing Carbon collections, controller bindings, and audio routing when upgrading.

## Русский

Carbon VI работает с обычным настольным Spotify через Windows. Для управления через телефон в игре откройте клиент и войдите в аккаунт. Из сборки удалены инструмент изменения Spotify и экран его установки.

- В телефоне доступны подборки с главной, плейлисты из медиатеки, поиск, любимые треки и очередь.
- Действия над треками выполняются через кнопки Spotify. Доступность команд зависит от версии клиента, аккаунта и прав на плейлист.
- При обновлении сохраняются локальные подборки Carbon, привязки кнопок и настройки выхода звука.

# Carbon VI 0.6.4 Alpha

- Added complete English and Russian README files, gameplay screenshots, an installation guide, and release notes.
- Named the full install archive `Carbon-VI-v0.6.4-Windows-x64.zip` and included the bilingual installation guide.
- Fixed the path to the downloaded Spicetify bundle in the online packaging workflow.

## Русский

- Добавлены полные README на английском и русском, игровые скриншоты, руководство по установке и описание релиза.
- Полный установочный архив получил имя `Carbon-VI-v0.6.4-Windows-x64.zip`. В него включено руководство на двух языках.
- Исправлен путь к скачанному комплекту Spicetify при сборке с сетью.

# Carbon VI 0.6.3 Alpha

- Сборка на основе 0.6.0. Установка через папку модов VODKA и работа с обычным настольным Spotify.
- В телефоне доступны треки из плейлистов, любимые и очередь, которые показывает клиент Spotify. Действия над треками передаются штатным элементам управления Spotify.
- Spicetify по желанию. Мод проверяет версию Spotify, сохраняет настройки в отдельном профиле и сверяет резервную копию перед применением. При несовместимой версии доступен обычный режим.
- Поддерживаются управление стрелками и крестовиной, настраиваемые горячие клавиши и вывод в радио, наушники или динамик телефона.
- Установка телефона по имени `vodka.exe` или по наличию VISE и Luau рядом с другим раннером. Радио рассчитано на игру Xbox 1.0.2.1.

## English

Based on 0.6.0. Install through VODKA’s mod folder and use the standard Spotify client to browse available playlists, liked songs and the play queue. Optional Spicetify setup checks the installed client version and backs up Spotify before applying changes.

# Carbon VI 0.6.0 Alpha

- Чёрно-зелёное оформление, шестерёнка настроек и возможность выключить анимации.
- Назначение клавиш и кнопок нажатием прямо в игровом телефоне. Список кнопок и сброс доступны там же.
- B / Circle возвращает к предыдущему экрану внутри приложения.
- Отдельный принудительный режим звука из кармана и автоматический переход на динамик без активного приёмника.
- Телефон показывает ожидание звука, если динамик готов, а сигнал от настольного Spotify ещё не поступил.

## English

Green and black theme, a settings gear, and an animation toggle. Press a key or button in Settings to bind an action. B / Circle returns to the previous screen. Select Pocket speaker to route Spotify to the phone regardless of the active game radio, or Automatic for handoff.

# Carbon VI 0.5.1 Alpha

- Горячие клавиши выключены при новой установке. Назначения выбираются в телефоне и сохраняются при обновлении.
- Xbox и DualSense работают одновременно. Добавлены LT/L2, RT/R2, стики, кнопки подтверждения, View/Create и Menu/Options.
- Подключение с зажатой кнопкой и возврат фокуса не запускают горячие клавиши. Смена трека через радиоколесо выключена по умолчанию.
- Добавлены тесты назначения и отключения, дублирующихся назначений, USB/Bluetooth-отчётов и одновременного ввода геймпадов.

## English

Shortcuts are disabled until assigned in Settings. Existing choices are preserved. Xbox and DualSense can both contribute input, including triggers and stick clicks. The optional radio-wheel skip is off by default.

# Carbon VI 0.5.0 Alpha

- Новая чёрно-фиолетовая иконка и палитра телефона, короткие переходы между страницами и плавная рамка выбора.
- Настраиваемые клавиши и кнопки геймпада для динамика, открытия приложения и колеса станций.
- При явном включении динамика Carbon VI возобновляет проигрывание после готовности аудиовыхода.
- Полный архив для VODKA с VISE Phone Glass и исходники выпуска с контрольными суммами.

Выбор конкретной станции остаётся в игровом колесе. Для прямого доступа к задним лепесткам требуется DualSense Edge в HID-режиме.

## English

- Black and violet phone theme with a new icon, short page transitions, and animated focus.
- Rebindable keyboard and controller shortcuts for the pocket speaker, phone app, and radio wheel.
- Explicitly enabling the pocket speaker resumes playback when the output is ready.
- VODKA bundle, source archive, and SHA-256 checksums prepared for GitHub Releases.

Select Carbon VI in the game's station wheel. Independent rear paddle input is available for DualSense Edge over HID.
