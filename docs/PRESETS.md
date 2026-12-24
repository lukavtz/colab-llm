# Пресеты моделей

Все пресеты откалиброваны под бесплатную **Google Colab Tesla T4** (`15 ГБ VRAM`, `12.7 ГБ RAM`, `CUDA 13`).

## LLM-пресеты (`llama-server` + OpenAI API)

| Пресет | Модель / квант | N-gram | Контекст / слоты | KV-кэш | VRAM | Скорость | Когда выбирать |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **T4 Fast** *(по умолчанию)* | `Qwen4-35B-A3B Uncensored IQ2_S` | `IQ4_NL` (11.5 ГБ) | `48K` / `np 3` | `f16` unified | `~13.9 / 15.3 GiB` | `~30–33 tok/s` gen, `~360 tok/s` prefill | Лучший баланс для чата, кода и 1–2 субагентов |
| **T4 Quality** | `Qwen4-35B-A3B Uncensored IQ2_S` | `Q8_0` (21.8 ГБ) | `48K` / `np 3` | `f16` unified | `~13.9 / 15.3 GiB` | `~16–20 tok/s` gen, `~360 tok/s` prefill | Чуть точнее фактологическая память |
| **T4 Max Context** | `Qwen4-35B-A3B Uncensored IQ2_S` | `IQ4_NL` (11.5 ГБ) | `64K` / `np 1` | `f16` unified | `~13.8 / 15.3 GiB` | `~30 tok/s` gen | Один длинный диалог / соло-агент |
| **Muse Glimmer 30B** | `Muse-Glimmer-1.5-30B Uncensored RCO 10.65G` + `dflash-Q4_0` | — (single shard + drafter) | `16K` / `np 1` | `f16` unified | `~12.1 / 15.3 GiB` | `~11.4 tok/s` gen (`3.8×`) | Ускоренный `draft-dflash2` (lossless, `66%` accept, `-2.1%` Top-1 vs `IQ3_S`) |

> **Почему нативный `f16` KV вместо `q8_0`?**
> На архитектуре Tesla T4 (Turing `sm_75`) квантованный KV-кэш включает медленный fallback, из-за чего prefill проседает в 6 раз (`56` против `360 tok/s`), а генерация падает до `~10 tok/s`. Нативный `f16` KV с `--kv-unified` заметно быстрее.

> **Какая потеря качества у `Qwen4-35B-A3B GSQ-RCO IQ2_S`?**
> По официальным замерам ISTA-DASLab (AIME25, GPQA-Diamond, LiveCodeBench v6, Terminal-Bench 2.1, DeepSWE 1.1), `GSQ-RCO IQ2_S` сохраняет **95.3%** качества оригинального 69-гигабайтного BF16 (**~4.7% потери**).

---

## Пресеты генерации изображений (`SDXL` + Native TUI Studio)

| Пресет | Модель | Стиль | Время (`1024×1024`) | VRAM | Примечание |
| --- | --- | --- | --- | --- | --- |
| **WAI Studio (IMG)** | `dhead/wai-nsfw-illustrious-sdxl-v140-sdxl` | Аниме / 2.5D / иллюстрации | `~22–40 с` | `~10.5 GiB` | Danbooru-теги (`1girl, solo, ...`), 0% цензуры |
| **RealVisXL V5** | `SG161222/RealVisXL_V5.0` | Фотореализм (люди, сцены, свет) | `~22–40 с` | `~10.5 GiB` | Естественный английский текст, 0% цензуры |

Подробнее про генерацию картинок — в [IMAGE_STUDIO.md](IMAGE_STUDIO.md).
