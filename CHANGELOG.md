# Changelog

## [v0.2.4] — 2026-12-24

### Добавлено
- **Полная локализация интерфейса (Русский / English)** через новый модуль `src/i18n.rs`.
- **Экран выбора языка при первом запуске** (`Screen::Language`) — двуязычные карточки `Русский` / `English`, мгновенное переключение стрелками `←/→`, сохранение в `config.toml`.
- Пункт **«Язык / Language»** в самом верху **Настроек** — язык можно менять в любой момент.
- Переведены все экраны, шаги деплоя, описания/бейджи пресетов, настройки, модальные окна (OAuth, выход), Image Studio, подсказки и все toast-уведомления.

## [v0.2.3] — 2026-12-24

### Добавлено
- Красивые one-line установщики **`install.sh`** (Linux & macOS) и **`install.ps1`** (Windows PowerShell) с ASCII-баннером, автоопределением ОС и архитектуры (`amd64` / `arm64`), индикацией прогресса, проверкой/обновлением `PATH`, снятием macOS quarantine и поддержкой `--version` / `--uninstall`.
- Расширена матрица релизов и `colab-llm update` до **6 таргетов**: `linux-x86_64`, `linux-arm64`, `macos-arm64`, `macos-x86_64`, `windows-x86_64`, `windows-arm64`.
- Улучшено сообщение `colab-llm update`, когда локальная версия новее последнего опубликованного релиза.

## [v0.2.2] — 2026-12-24

### Добавлено
- Встроенная команда **`colab-llm update`** — автоматически скачивает последний GitHub Release под текущую ОС/архитектуру (Linux `x86_64`, macOS `arm64`/`x86_64`, Windows `x86_64`) и атомарно заменяет бинарник.
- Фоновая проверка обновлений при запуске TUI — если вышел новый релиз, появляется ненавязчивое уведомление `Update available: vX.Y.Z — run: colab-llm update`.
- Флаги **`--version` (`-V`)** и **`--help` (`-h`)**.

## [v0.2.1] — 2026-12-24

### Улучшено
- **Muse Glimmer 1.5 30B ускорен в 3.8× на Colab T4 (`3.0 → 11.4 tok/s`)!**
  - Переведён на новый квант `Muse-Glimmer-1.5-30B-Uncensored-RCO-10650M-IQ3_S_RCO.gguf` (`10.65 ГБ`, всего `−2.1%` Top-1 от старого `IQ3_S`).
  - Добавлен lossless speculative drafter `dflash-Muse-Glimmer-1.5-30B-Q4_0.gguf` (`1.57 ГБ`, `0.0%` потерь качества, `66%` acceptance rate при `--spec-type draft-dflash2`).
  - Оптимизированы параметры под T4: `-c 16384 -np 1 -ngl 99 -fa on -ngld 99` (`~12.1 / 15.3 GiB VRAM`).
- Автоматическая миграция старого пресета `muse-glimmer-30b` в существующем `config.toml`.
- Добавлена поддержка поля `draft_file` в `Preset` для любых GGUF speculative-драфтеров.

## [v0.2.0] — 2026-12-24

### Добавлено
- Кроссплатформенная поддержка: Linux `x86_64`, macOS `arm64` / `x86_64`, Windows `x86_64` (через `src/platform.rs`, `clip.exe`, `cmd /C start`).
- GitHub Actions **CI** (`ubuntu-latest`, `macos-latest`, `windows-latest`) и **Release** (сборка под все 4 таргета и публикация релиз-архивов).
- **Native TUI Image Studio** с автопереходом после деплоя, живым индикатором Keep-Alive, выбором формата/шагов/CFG/seed, чипами качества, галереей и автосохранением в `~/Pictures/colab-llm/`.
- Пресеты изображений **`RealVisXL V5`** (фотореализм) и **`WAI Studio (IMG)`** (`WAI-NSFW-Illustrious`, аниме).
- Пресет **`Muse Glimmer 1.5 30B Uncensored`** (`AtomicChat`, `IQ3_S`).
- Автоматический DNS-fallback через **Cloudflare DoH (`1.1.1.1`)** для свежих `*.trycloudflare.com` доменов.
- Русская документация (`README.md`, `docs/SETUP.md`, `docs/PRESETS.md`, `docs/IMAGE_STUDIO.md`), hero-баннер и реальные скриншоты.

### Улучшено
- Обновлённый дизайн экрана **Quick Launch** (скруглённые/двойные рамки, shimmer, мерцающие звёздочки, мини-бары VRAM).
- Прямой переход в `IMAGE STUDIO` (`[i]`) и `Dashboard` (`[d]`) прямо с экрана `Home`, если сервер уже запущен.
- Изолированные шаги деплоя для Image Studio (без упоминания `llama-server` и `pi`).

### Исправлено
- Пропуск повторной загрузки `llama-server`, если бинарник уже присутствует и работает на Colab VM.
- Убран Unix-only вызов `which` во всех модулях.
- Исправлен `pkill` в `start_image_studio.py` и добавлены более частые лог-сообщения для предотвращения таймаутов WebSocket.

---

## [v0.1.0] — 2026-12-21

- Первый релиз `colab-llm` на Rust (`ratatui` + `crossterm` + `tokio`).
- **Setup Wizard** (4 шага), встроенная OAuth-модалка Google Sign-In.
- 3 проверенных пресета `Qwen4-35B-A3B Uncensored` (`T4 Fast`, `T4 Quality`, `T4 Max Context`).
- Live Dashboard с VRAM/RAM-полосками, скоростью `tok/s`, фоновым Keep-Alive и автонастройкой `pi`.
