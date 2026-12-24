<div align="center">

<img src="docs/assets/banner.jpg" alt="colab-llm banner" width="100%" />

# `colab-llm`

**Нативный Rust TUI-оркестратор для запуска LLM и генерации изображений на бесплатной Google Colab Tesla T4 — в одно нажатие.**

[![Release](https://img.shields.io/badge/version-0.2.3-7c5cff?style=flat-square)](https://github.com/lukavtz/colab-llm/releases/tag/v0.2.3)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/built%20with-Rust%20%2B%20ratatui-00d4ff?style=flat-square)](https://ratatui.rs/)
[![Platforms](https://img.shields.io/badge/platforms-Linux%20%7C%20macOS%20%7C%20Windows%20(WSL2)-38d39f?style=flat-square)](docs/SETUP.md)
[![Colab](https://img.shields.io/badge/GPU-Colab%20Tesla%20T4-f59e0b?style=flat-square)](docs/PRESETS.md)

[Быстрый старт](#-быстрый-старт) •
[Скриншоты](#-скриншоты) •
[Пресеты](#-пресеты-моделей) •
[Image Studio](#-native-tui-image-studio) •
[Документация](#-документация)

</div>

---

## Что это такое?

**`colab-llm`** — один нативный бинарник (без тяжёлых зависимостей и без ручных ноутбуков), который сам разворачивает на вашей Google Colab GPU:

- **OpenAI-совместимый LLM API** на базе `llama-server` с персональным `--api-key`, защитой `401`, Cloudflare-туннелем и **автоматической интеграцией с `pi`**.
- **Native TUI Image Studio** для генерации изображений прямо в терминале (**`RealVisXL V5`** для фотореализма и **`WAI-NSFW-Illustrious`** для аниме/иллюстраций) — с автосохранением в `~/Pictures/colab-llm/` и опциональным Web UI.
- **Фоновый Keep-Alive** (пинг ядра каждые 25 с), чтобы бесплатный Google Colab **не отключал VM по простою**, пока вы работаете.
- **First-Run Setup Wizard** (4 шага) и встроенная **OAuth-модалка** Google Sign-In — программой легко делиться с друзьями, ничего личного в бинарнике не хранится.

---

## Скриншоты

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/assets/screenshot-home.jpg" alt="Quick Launch Home Screen" />
      <br/><sub><b>Quick Launch</b> — пресеты, анимированный ASCII-логотип и ракета</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/assets/screenshot-dashboard.jpg" alt="Live Dashboard" />
      <br/><sub><b>Live Dashboard</b> — VRAM / RAM, tok/s, PID, Keep-Alive и копирование URL/ключа</sub>
    </td>
  </tr>
</table>

---

## Native TUI Image Studio

Генерируйте изображения **`1024×1024`** прямо из терминала (клавиша **`i`** на дашборде или автоматически после деплоя) — живой индикатор Keep-Alive, выбор формата (`1:1`, `3:4`, `4:3`, `9:16`, `16:9`), шаги, CFG, seed, чипы качества и открытие результата по **`o`**.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/assets/sample-anime.png" width="380" alt="WAI-NSFW-Illustrious sample" />
      <br/><sub><b>WAI-NSFW-Illustrious</b> — аниме / 2.5D, <code>1024×1024</code></sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/assets/sample-photo.png" width="380" alt="RealVisXL V5 sample" />
      <br/><sub><b>RealVisXL V5</b> — фотореализм, <code>1024×1024</code></sub>
    </td>
  </tr>
</table>

---

## Пресеты моделей

Все пресеты проверены вживую на бесплатной **Google Colab Tesla T4** (`15 ГБ VRAM`, `12.7 ГБ RAM`, `CUDA 13`):

| Пресет | Тип | Модель / квант | Контекст / формат | VRAM | Скорость |
| --- | :---: | --- | --- | --- | --- |
| **T4 Fast** *(default)* | LLM | `Qwen4-35B-A3B Uncensored IQ2_S` + `ngram-IQ4_NL` | `48K`, `np 3`, `f16` KV | `~13.9 GiB` | `~30–33 tok/s` |
| **T4 Quality** | LLM | `Qwen4-35B-A3B Uncensored IQ2_S` + `ngram-Q8_0` | `48K`, `np 3`, `f16` KV | `~13.9 GiB` | `~16–20 tok/s` |
| **T4 Max Context** | LLM | `Qwen4-35B-A3B Uncensored IQ2_S` + `ngram-IQ4_NL` | `64K`, `np 1`, `f16` KV | `~13.8 GiB` | `~30 tok/s` |
| **Muse Glimmer 30B** | LLM | `Muse-Glimmer-1.5-30B RCO 10.65G` + `dflash-Q4_0` | `16K`, `np 1`, `f16` KV | `~12.1 GiB` | `~11.4 tok/s` (`3.8×`) |
| **WAI Studio (IMG)** | IMG | `WAI-NSFW-Illustrious SDXL` | `1024×1024`, FP16 | `~10.5 GiB` | `~22–40 s` |
| **RealVisXL V5** | IMG | `SG161222/RealVisXL_V5.0` | `1024×1024`, FP16 | `~10.5 GiB` | `~22–40 s` |

Подробнее про выбор пресетов и бенчмарки — в **[docs/PRESETS.md](docs/PRESETS.md)**.

---

## Быстрый старт

### 1. Установка одной командой (auto: `amd64` / `arm64`)

**Linux / macOS:**
```bash
curl -fsSL https://raw.githubusercontent.com/lukavtz/colab-llm/main/install.sh | bash
```

**Windows (PowerShell):**
```powershell
irm https://raw.githubusercontent.com/lukavtz/colab-llm/main/install.ps1 | iex
```

> Скрипты сами определяют ОС и архитектуру (`amd64` / `arm64`), скачивают последний релиз с GitHub, ставят бинарник и проверяют `PATH`.
> На Windows для деплоя в Colab рекомендуется запускать `install.sh` внутри **WSL2** (так как официальный `google-colab-cli` поддерживает Linux и macOS).

<details>
<summary><b>Или скачать архив вручную (6 сборок: amd64 + arm64)</b></summary>

- **Linux amd64 (`x86_64`):** `colab-llm-linux-x86_64.tar.gz`
- **Linux arm64 (`aarch64`):** `colab-llm-linux-arm64.tar.gz`
- **macOS Apple Silicon (`arm64`):** `colab-llm-macos-arm64.tar.gz`
- **macOS Intel (`x86_64`):** `colab-llm-macos-x86_64.tar.gz`
- **Windows amd64 (`x86_64`):** `colab-llm-windows-x86_64.zip`
- **Windows arm64 (`aarch64`):** `colab-llm-windows-arm64.zip`

```bash
tar -xzf colab-llm-linux-x86_64.tar.gz
chmod +x colab-llm
./colab-llm
```
</details>

### 2. Запустить
```bash
colab-llm
```

Обновиться до последнего релиза с GitHub в любой момент:
```bash
colab-llm update
```

1. На первом запуске пройди **Setup Wizard** (30 секунд).
2. Выбери пресет стрелками **`←` / `→`** и нажми **`Enter`**.
3. При первом деплое подтверди вход в Google прямо в модальном окне (**`Ctrl+Y`** копирует ссылку).
4. После старта:
   - в LLM-режиме нажми **`c`** / **`k`** (скопировать URL / API-ключ) или **`p`** (открыть **`pi`**);
   - в Image-режиме откроется **`IMAGE STUDIO`** — настраивай промпт и жми **`g`**.

---

## Архитектура

```text
colab-llm/
├── src/
│   ├── main.rs            # Event loop, клавиатура, асинхронный запуск задач
│   ├── app.rs             # Состояние экранов, пресетов и модалок
│   ├── config.rs          # ~/.config/colab-llm/config.toml и встроенные пресеты
│   ├── colab.rs           # Обёртка над colab CLI (автоустановка, OAuth, exec, stop)
│   ├── pipeline.rs        # Пайплайн деплоя LLM и Image Studio
│   ├── image_studio.rs    # Нативный генератор изображений (DoH fallback, PNG save)
│   ├── clipboard.rs       # Буфер обмена (wl-copy / pbcopy / xclip / clip.exe)
│   ├── platform.rs        # Кроссплатформенный поиск бинарников в PATH
│   ├── clients/pi.rs      # Автообновление ~/.pi/agent/models.json и settings.json
│   └── ui/                # Экраны ratatui + ASCII-арт и анимации
├── scripts/               # Вшиваются в бинарник через include_str!
│   ├── setup_binary.py
│   ├── download_model.py
│   ├── start_server.py
│   ├── start_tunnel.py
│   ├── start_image_studio.py
│   ├── poll_metrics.py
│   └── image_studio/      # Встроенный Web UI и FastAPI-сервер
├── docs/                  # Документация и медиа-ассеты
└── .github/workflows/     # CI (тесты на 3 ОС) и Release (сборка под 4 таргета)
```

---

## Документация

- **[Установка и настройка (включая друга и WSL2)](docs/SETUP.md)**
- **[Пресеты, VRAM и бенчмарки](docs/PRESETS.md)**
- **[Native TUI Image Studio и советы по промптам](docs/IMAGE_STUDIO.md)**
- **[История изменений (CHANGELOG.md)](CHANGELOG.md)**
- **[Лицензия MIT (LICENSE)](LICENSE)**

---

<div align="center">
  <sub>Сделано на Rust + ratatui + tokio • Адаптируется под ANSI-тему терминала (Omarchy, Kitty, Ghostty, Alacritty и др.)</sub>
</div>
