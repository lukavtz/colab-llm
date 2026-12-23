# Установка и первый запуск

## 1. Скачать готовый релиз

Перейди в раздел **Releases** репозитория и скачай архив под свою систему:

| Система | Архив | Примечание |
| --- | --- | --- |
| Linux x86_64 | `colab-llm-linux-x86_64.tar.gz` | Нативная работа из коробки |
| macOS Apple Silicon (M1–M4) | `colab-llm-macos-arm64.tar.gz` | Нативная работа из коробки |
| macOS Intel | `colab-llm-macos-x86_64.tar.gz` | Нативная работа из коробки |
| Windows x86_64 | `colab-llm-windows-x86_64.zip` | Сам TUI запускается нативно, но для деплоя в Colab рекомендуется Linux-сборка внутри **WSL2** (ограничение `google-colab-cli`) |

### Linux / macOS
```bash
tar -xzf colab-llm-linux-x86_64.tar.gz
chmod +x colab-llm
./colab-llm
```

При желании можно положить бинарник в `$PATH`:
```bash
mv colab-llm ~/.local/bin/colab-llm
```

### Windows (через WSL2 — рекомендуется)
1. Открой терминал **WSL2** (Ubuntu).
2. Скачай и распакуй `colab-llm-linux-x86_64.tar.gz`.
3. Запусти `./colab-llm`.

---

## 2. Первый запуск (Setup Wizard)

При первом запуске автоматически открывается **Setup Wizard** (4 шага):

1. **Welcome** — имя Colab-сессии (по умолчанию `qwen4`).
2. **Preset** — пресет по умолчанию (рекомендуется `T4 Fast` для LLM или `RealVisXL V5` для фото).
3. **Binary** — источник `llama-server` для LLM-режима:
   - **Download URL** (рекомендуется для друзей): ссылка на бинарник `llama-server` под Linux CUDA 13 (например, из GitHub Releases) — Colab VM скачает его напрямую за ~2 секунды.
   - **Local binary**: путь к локальному файлу `llama-server`, если он лежит на диске (программа сама ищет его рядом с собой).
4. **Finish** — автонастройка `pi`, фоновый `Keep-Alive` и личный случайный API-ключ (`sk-colab-...`).

Все настройки сохраняются локально в `~/.config/colab-llm/config.toml`. Ни один личный токен или ключ в бинарник не зашивается.

---

## 3. Авторизация Google Colab

Если `google-colab-cli` ещё не установлен, `colab-llm` **сам установит его** (`uv tool install google-colab-cli` или `pip install --user google-colab-cli`).

При первом деплое откроется встроенная модалка **Google Sign-In**:
1. Нажми **`Ctrl+Y`**, чтобы скопировать OAuth-ссылку, и открой её в браузере.
2. Подтверди доступ — Google выдаст код авторизации.
3. Вставь код в окно и нажми **`Enter`**.

Токен кэшируется в системном keyring.

---

## 4. Сборка из исходников

```bash
git clone https://github.com/lukavtz/colab-llm.git
cd colab-llm
cargo test
cargo build --release
```

Готовый бинарник появится в `target/release/colab-llm`.
