# BLACKSITE — тестирование

## Автоматические проверки

Из корня репозитория выполняются:

~~~bash
cargo fmt --all -- --check
cargo check --workspace
cargo clippy --workspace --all-targets
cargo build --workspace
cargo test --workspace
cargo test -p voice
~~~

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

- Убедиться, что существующая Steam-сессия не завершается и не меняется.
- Подтвердить запуск собственного экземпляра Steam с -silent.
- Подтвердить авторизацию и запуск CS2 AppID 730.
- Проверить Steamworks/VAC штатными средствами.
- Убедиться, что завершаются только steamwebhelper.exe потомки собственного Steam PID.
- Проверить повторное создание WebHelper и переключатель BLACKSITE_KEEP_STEAMWEBHELPER=1.
- Проверить закрытие Steam после выхода из игры и несколько последовательных запусков.

## Память

Основная метрика бюджета — Private Working Set. Working Set и Private Commit записываются отдельно. CS2 исключён. Если Windows не даёт прочитать часть процессов или не предоставляет Private Working Set, замер считается неполным и не подтверждает 150 MiB.
