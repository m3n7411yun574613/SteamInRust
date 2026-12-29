# BLACKSITE — архитектура

## Общая схема

BLACKSITE — нативное desktop-приложение на Rust с интерфейсом egui/eframe. Проект собирается как Cargo workspace и использует существующие crates SteamInRust. Для части игр доступна собственная steamclient DLL; игры с античитом и Steam DRM передаются официальному Steam.

## Desktop и UI

- apps/desktop/src/main.rs — вход в процесс, запуск окна и диагностика.
- apps/desktop/src/app.rs — корневое состояние приложения, клиент, локальные настройки и страницы.
- apps/desktop/src/shell.rs и shell_client.rs — компоновка окна и навигация.
- apps/desktop/src/builtin/ — встроенные разделы, в том числе Library, Downloads, Settings, Screenshots и COMMS.
- apps/desktop/src/overlay.rs и crates/steamclient/src/overlay/ — оставшиеся overlay-компоненты. В релизном сценарии BLACKSITE игровой overlay отключён, однако модули не удалены полностью.

## Запуск игр

crates/client/src/launch.rs определяет LaunchMode:
- SteamInRust — для игр без обнаруженного anti-cheat/Steam DRM при наличии подходящей собственной DLL.
- OfficialSteam — для игр, которым необходим официальный Steam, включая античит и Steam DRM.
- Другие режимы отвечают за запуск без Steam и совместимость через Wine/CrossOver.

run_through_steam():
1. Находит установленный steam.exe.
2. При необходимости запускает официальный клиент с -silent.
3. Ожидает авторизованную сессию.
4. Запрашивает -applaunch для AppID.
5. Для CS2 AppID 730, если Steam запущен самим BLACKSITE, запускает steam_process::trim_webhelpers_and_measure().
6. После игры может штатно закрыть только тот Steam, который запустил сам клиент.

## Steam processes и память

crates/client/src/steam_process.rs:
- получает snapshot через Toolhelp;
- строит дерево потомков заданного Steam PID;
- выбирает steamwebhelper.exe среди потомков;
- запрашивает завершение выбранных процессов;
- снимает новый snapshot и измеряет память BLACKSITE и доступных Steam runtime процессов.

Private Working Set — основная метрика целевого лимита. Working Set и Private Commit считаются отдельно. CS2 не включается. Steam Client Service может находиться вне дерева процесса. Windows может отказать в доступе к отдельным счётчикам, делая итог неполным.

**Ограничение безопасности:** текущая реализация опирается на PID, собранные в первоначальном snapshot. Перед релизом нужно перепроверять принадлежность и идентичность процесса непосредственно перед завершением, чтобы исключить гонку повторного использования PID.

## Установщик и упаковка

- apps/installer/src/main.rs — режимы установки, обновления и удаления.
- apps/installer/src/wizard.rs — UI и прогресс.
- apps/installer/src/work.rs — распаковка payload, замена файлов, ярлыки, регистрация и удаление.
- apps/installer/build.rs — встраивание ZIP payload в Setup EXE.
- xtask/src/main.rs — release-сборка приложения, stage, payload ZIP, Setup EXE, Portable ZIP и SHA-256.

Установка per-user, без запроса административных прав. Пользовательские данные лежат вне каталога программы. Удаление и восстановление HKCU registry entries выполняются через Win32 Registry API, чтобы не зависеть от локализации вывода reg.exe. Проверка блокировки EXE использует временное переименование с обязательным восстановлением; при ошибке восстановления выполняется резервное копирование файла и возвращается явная ошибка. Замена одного файла имеет rollback, но весь набор обновления пока не транзакционный.

## COMMS

COMMS переиспользует Steam group/chat state и существующий voice state machine и Opus engine. Отдельный аудиопроцесс или независимый транспорт не создаётся. Discord interoperability не реализована и не должна заявляться как готовая функция.

## Лицензии

В репозитории есть LICENSE GPL-3.0 и исторический LICENSE-MIT-HISTORICAL. Их наличие не заменяет аудит лицензий зависимостей, ресурсов, DLL и условий распространения перед релизом. Авторство и уведомления исходного проекта должны сохраниться при переносе.
