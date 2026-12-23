# Native TUI Image Studio

`colab-llm` включает встроенную студию генерации изображений **прямо в терминале** (без необходимости открывать браузер), при этом в фоне автоматически работает **Keep-Alive**, чтобы Google Colab не отключал VM по простою.

## Примеры генераций с бесплатной Colab Tesla T4 (`1024×1024`)

<table>
  <tr>
    <td align="center">
      <img src="assets/sample-anime.png" width="420" alt="WAI-NSFW-Illustrious cyberpunk anime" />
      <br/><sub><b>WAI-NSFW-Illustrious</b> — 1024×1024, 24 шага</sub>
    </td>
    <td align="center">
      <img src="assets/sample-photo.png" width="420" alt="RealVisXL V5 photorealism" />
      <br/><sub><b>RealVisXL V5</b> — 1024×1024, 24 шага</sub>
    </td>
  </tr>
</table>

---

## Управление в `IMAGE STUDIO`

| Клавиша | Действие |
| --- | --- |
| `↑` / `↓` (`j` / `k`) | Переход между полями (`Prompt`, `Negative`, `Ratio`, `Steps`, `CFG`, `Seed`, `Quality`) |
| `←` / `→` (`h` / `l`) | Изменить формат (`1:1`, `3:4`, `4:3`, `9:16`, `16:9`), шаги (`12–40`), CFG (`2.0–10.0`) |
| `Enter` | Редактировать выбранное текстовое поле (`Prompt`, `Negative`, `Seed`) |
| `1`–`4` | Быстро вкл/выкл чипы качества (`masterpiece`, `ultra-detailed`, `cinematic`, `bokeh`) |
| `g` | Запустить генерацию (асинхронно, Keep-Alive продолжает работать!) |
| `o` | Открыть выбранную картинку в системном просмотрщике |
| `y` | Скопировать путь к PNG в буфер обмена |
| `[` / `]` | Переключаться по истории генераций за сессию |
| `Esc` / `b` | Вернуться на Live Dashboard |

Все сгенерированные PNG автоматически сохраняются в **`~/Pictures/colab-llm/`**.

---

## Советы по промптам

- **RealVisXL V5 (фотореализм):** выключи чип **`1` (`masterpiece`)** и пиши обычными английскими фразами:
  ```text
  candid photograph of a young woman in a cozy coffee shop at sunset, warm golden light, natural skin texture, 50mm lens, shallow depth of field
  ```
- **WAI-NSFW-Illustrious (аниме):** оставь включённым чип **`1`** и используй короткие английские теги через запятую:
  ```text
  1girl, solo, silver hair, glowing blue eyes, cyberpunk jacket, rainy neon Tokyo street at night
  ```

---

## Встроенный Web UI (опционально)

Помимо нативного TUI, на Colab VM одновременно поднимается защищённый API-ключом тёмный glassmorphic Web UI (`scripts/image_studio/index.html` + `server.py`). Ссылку с автовходом (`?key=...`) можно скопировать на дашборде клавишей **`c`**.

## Защита от задержки DNS

Для свежих доменов `*.trycloudflare.com` `colab-llm` автоматически использует fallback через **Cloudflare DoH (`1.1.1.1`)**, если локальный DNS ещё не успел обновить запись.
