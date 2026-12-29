# BLACKSITE — установка

## Статус

BLACKSITE пока экспериментальный. Не считайте Setup EXE или Portable ZIP стабильным публичным релизом до прохождения Windows smoke-тестов.

## Setup EXE

Установщик работает в режиме per-user и не должен требовать прав администратора. Каталог по умолчанию: %LOCALAPPDATA%\Programs\SteamInRust.

Setup создаёт ярлыки по выбору пользователя, регистрирует приложение в разделе установленных программ Windows и хранит пользовательские данные отдельно от каталога приложения.

При удалении можно выбрать, удалять ли также настройки, сохранённые входы и кэш из %APPDATA%\SteamInRust и %LOCALAPPDATA%\SteamInRust. Без этого выбора пользовательские данные сохраняются.

## Portable ZIP

Распакуйте архив в доступную для записи папку и запускайте steam-rs.exe. Установка в систему не требуется. Не переносите DLL в системные каталоги Windows.

В архив должны входить исполняемый файл, Steam client DLL нужных архитектур, файлы LICENSE (GPL-3.0-or-later) и LICENSE-MIT-HISTORICAL, русское README, документацию BLACKSITE и эту инструкцию. Если 32-битный MinGW отсутствует при сборке, DLL для 32-битных игр может не включаться.

## Сборка

Нужны Rust stable, CMake и toolchain платформы. Для Windows используется MSYS2/MinGW x64; для DLL 32-битных игр требуется MinGW i686.

~~~bash
cargo build --workspace
cargo test --workspace
cargo xtask package
~~~

Windows-артефакты появляются в target/package/dist/:
- BLACKSITE-Setup-<version>.exe
- BLACKSITE-<version>-portable.zip
- SHA256SUMS.txt

## Запуск CS2

Для CS2 требуется установленный и авторизованный официальный Steam. BLACKSITE может запустить его в тихом режиме, но не заменяет авторизацию, Steamworks или VAC. Не удаляйте Steam DLL из каталога Steam и не пытайтесь обходить античит.

## Журналы

- Ошибки Setup: %TEMP%\SteamInRust-Setup.log.
- Ошибка финального удаления папки после закрытия uninstall.exe: %TEMP%\BLACKSITE-Uninstall.log.
