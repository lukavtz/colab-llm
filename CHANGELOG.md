# Changelog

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
