# BLACKSITE — тестирование

## Автоматические проверки

Последний завершённый прогон с отрицательным результатом: Windows CI #100 — cargo check --workspace прошёл, Clippy остановился на clippy::never_loop в crates/client/src/pics.rs:234; build/tests/package после него не запускались, macOS job отменён. Ошибка исправлена в b5a5aa6. Run #102 был отменён, #103 superseded последующим усилением PID-идентичности; актуальный Windows/macOS CI ещё должен завершиться.

Из корня репозитория выполняются:

~~~bash
cargo check --workspace
cargo clippy --workspace --all-targets
cargo build --workspace
cargo test --workspace
cargo test -p voice
~~~

`cargo fmt --all -- --check` был выполнен, но не прошёл из-за форматировочных расхождений в 316 Rust-файлах существующей кодовой базы. Это не исправляется массовым автоформатированием в рамках фикса установщика: такой diff затронул бы сотни несвязанных файлов. До отдельной нормализации форматирования эта команда остаётся ручной проверкой и не блокирует CI.

GitHub Actions запускает проверки на Windows и macOS. На macOS дополнительно собирается Windows steamclient через MinGW. Windows preview job выполняет cargo xtask package, запускает тест содержимого встроенного payload Setup и проверяет состав Portable ZIP, размер Setup EXE и контрольные суммы SHA-256.

## Установщик

На чистой Windows VM или отдельной тестовой учётной записи проверить:

1. Чистую установку в каталог по умолчанию и в путь с пробелами/кириллицей.
2. Создание ярлыков рабочего стола и меню «Пуск».
3. Регистрацию приложения в «Установленные приложения».
4. Первый запуск, выбор языка и сохранение настроек.
5. Обновление поверх старой версии с сохранением пользовательских данных.
6. Поведение при запущенном BLACKSITE и блокировке файлов.
7. Удаление без удаления пользовательских данных.
8. Удаление с выбором удаления настроек, сохранённых входов и кэша.
9. Ошибки доступа к файлам, реестру и папкам.
10. Фактическое исчезновение каталога после закрытия uninstall.exe; при сбое проверить %TEMP%\BLACKSITE-Uninstall.log.

## Portable ZIP и Setup EXE

- Распаковать ZIP в путь с пробелами и кириллицей.
- Проверить наличие steam-rs.exe, steamclient64.dll, steamclient.dll, steamclient32.dll, LICENSE, LICENSE-MIT-HISTORICAL, README.ru.md, BLACKSITE_STATUS.md, ROADMAP.md, TESTING.md, ARCHITECTURE.md, BLACKSITE_CHANGELOG.md, INSTALL.md и TROUBLESHOOTING.md.
- Запустить приложение без установки.
- Установить Setup EXE, затем обновить и удалить.
- Сверить SHA-256 по SHA256SUMS.txt.
- Убедиться, что временные .new, .old и .probe файлы не остаются без причины.

Создание артефакта CI не заменяет фактический запуск на Windows.

## Steam и CS2

- Unit-тесты `steam_process` проверяют вложенных WebHelper, исключение чужого Steam PID и отбрасывание PID, повторно использованного посторонним процессом. Runtime trimming получает исходный Steam process handle от `Child`, сверяет PID с реестром, проверяет image name/состояние и пересобирает дерево перед TerminateProcess; WebHelper handles закрываются через RAII. Фоновый delayed-shutdown watcher также хранит исходный `Child` и останавливается после его выхода/смены активного PID.
- Эти проверки не заменяют реальный smoke-test с запущенным Steam и CS2; завершённый Windows CI для текущего HEAD обязателен.

- Убедиться, что существующая Steam-сессия не завершается и не меняется.
- Подтвердить запуск собственного экземпляра Steam с -silent.
- Подтвердить авторизацию и запуск CS2 AppID 730.
- Проверить Steamworks/VAC штатными средствами.
- Убедиться, что завершаются только steamwebhelper.exe потомки собственного Steam PID.
- Проверить повторное создание WebHelper и переключатель BLACKSITE_KEEP_STEAMWEBHELPER=1.
- Проверить закрытие Steam после выхода из игры и несколько последовательных запусков.

## Память

Основная метрика бюджета — Private Working Set. Working Set и Private Commit записываются отдельно. CS2 исключён. Если Windows не даёт прочитать часть процессов или не предоставляет Private Working Set, замер считается неполным и не подтверждает 150 MiB.


### Регрессия миграции старых настроек

Тест `settings_from_before_theme_packages_still_load` проверяет, что старые темы Aurora/SteamInRust сопоставляются с `ui::themes::LEGACY_ID`, а не с новой темой BLACKSITE. Новая установка без legacy theme по-прежнему получает `DEFAULT_ID`. Run #105 выявил три устаревших ожидания в тесте; они исправлены без изменения production-логики.


### Порядок завершения вложенных WebHelper

Тест `nested_webhelpers_are_ordered_before_their_parents` проверяет, что WebHelper с большей глубиной дерева завершается раньше своего родителя, даже когда его PID численно меньше. Для sibling-процессов одной глубины используется PID по возрастанию. Run #107 подтвердил регрессию в старой PID-сортировке: 291 passed, 1 failed, 5 ignored; исправление глубинного обхода находится в следующем code commit.


### Встроенные темы и старые настройки

Текущие built-ins: `blacksite` (BLACKSITE — True Dark, client areas), `client` (Steam-like, client areas) и `steaminrust` (оригинальная классическая раскладка). Тесты сверяют areas с тем, что реально задано через TOML inheritance. Старые сохранённые `classic` id, которых больше нет среди built-ins, разрешаются в `DEFAULT_ID`; пользовательский radius при этом сохраняется. Эти изменения синхронизируют тесты с текущими файлами темы и не меняют production assets.


### Владение Steam-сессией

Unit-тесты SteamSessionOwnership проверяют три перехода: новый Steam запускается BLACKSITE и принадлежит ему; существующая авторизованная/неавторизованная сессия изначально внешняя; после успешного перезапуска unsigned session новый экземпляр принадлежит BLACKSITE. В run_through_steam ownership дополнительно сверяется с наличием удерживаемого Child. Если старый Steam не завершился за 60 секунд, новый процесс не запускается.
