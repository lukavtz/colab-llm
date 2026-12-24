use crate::app::App;
use crate::config::PresetKind;
use crate::i18n::{preset_badge, preset_description, preset_speed, Language};
use crate::ui::art;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph, Wrap};
use ratatui::Frame;

pub fn render(f: &mut Frame, app: &App, area: Rect) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),
            Constraint::Length(9),
            Constraint::Min(7),
        ])
        .split(area);

    render_banner(f, app, rows[0]);
    render_preset_cards(f, app, rows[1]);
    render_bottom_row(f, app, rows[2]);
}

fn render_banner(f: &mut Frame, app: &App, area: Rect) {
    let shimmer_colors = [Color::Cyan, Color::LightBlue, Color::Magenta, Color::LightCyan];
    let twinkle_a = if (app.tick / 5).is_multiple_of(2) { "✦" } else { "·" };
    let twinkle_b = if (app.tick / 5).is_multiple_of(2) { "·" } else { "✧" };

    let mut logo_lines: Vec<Line> = art::LOGO
        .iter()
        .enumerate()
        .map(|(idx, line)| {
            let color = shimmer_colors[((app.tick as usize / 5) + idx) % shimmer_colors.len()];
            let left = if idx == 1 { format!("{twinkle_a}  ") } else if idx == 3 { format!("{twinkle_b}  ") } else { "   ".into() };
            let right = if idx == 2 { format!("  {twinkle_a}") } else if idx == 4 { format!("  {twinkle_b}") } else { "   ".into() };
            Line::from(vec![
                Span::styled(left, Style::default().fg(Color::Yellow)),
                Span::styled(
                    *line,
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ),
                Span::styled(right, Style::default().fg(Color::Magenta)),
            ])
        })
        .collect();

    let tagline = art::shimmer_text(
        app.config.language.pick(
            "Оркестратор LLM и студии изображений для Google Colab в одно нажатие",
            "One-button LLM & Image Studio orchestrator for Google Colab",
        ),
        app.tick,
    );
    let mut sub_spans = vec![Span::styled("── ", Style::default().fg(Color::DarkGray))];
    for (ch, bright) in tagline {
        sub_spans.push(Span::styled(
            ch.to_string(),
            Style::default().fg(if bright { Color::White } else { Color::Gray }),
        ));
    }
    sub_spans.push(Span::styled(" ──", Style::default().fg(Color::DarkGray)));
    logo_lines.push(Line::from(sub_spans));

    let wave = art::pulse_wave(app.tick, 34);
    logo_lines.push(Line::from(Span::styled(
        wave,
        Style::default().fg(Color::DarkGray),
    )));

    f.render_widget(
        Paragraph::new(logo_lines).alignment(Alignment::Center),
        area,
    );
}

fn mini_bar(ratio: f64, width: usize) -> String {
    let filled = (ratio.clamp(0.0, 1.0) * width as f64).round() as usize;
    let empty = width.saturating_sub(filled);
    format!("{}{}", "▓".repeat(filled), "░".repeat(empty))
}

fn render_preset_cards(f: &mut Frame, app: &App, area: Rect) {
    let presets = &app.config.presets;
    let card_constraints: Vec<Constraint> = presets
        .iter()
        .map(|_| Constraint::Ratio(1, presets.len().max(1) as u32))
        .collect();
    let card_areas = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(card_constraints)
        .split(area);

    for (i, preset) in presets.iter().enumerate() {
        let selected = i == app.config.selected_preset;
        let is_image = preset.kind == PresetKind::Image;

        let border_color = if selected {
            if is_image { Color::Magenta } else { Color::Cyan }
        } else {
            Color::DarkGray
        };
        let border_type = if selected {
            BorderType::Double
        } else {
            BorderType::Rounded
        };
        let title_style = if selected {
            Style::default()
                .fg(if is_image { Color::Magenta } else { Color::Cyan })
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Gray)
        };
        let badge_color = match preset.id.as_str() {
            "t4-fast" => Color::Green,
            "t4-quality" => Color::Yellow,
            "t4-maxctx" => Color::LightCyan,
            "muse-glimmer-30b" => Color::LightBlue,
            _ => Color::Magenta,
        };
        let icon = match preset.id.as_str() {
            "t4-fast" => "⚡",
            "t4-quality" => "🎯",
            "t4-maxctx" => "📏",
            "muse-glimmer-30b" => "🧠",
            "realvisxl-v5-photo" => "📷",
            _ => "🎨",
        };
        let vram_ratio = match preset.id.as_str() {
            "t4-fast" => 0.91,
            "t4-quality" => 0.91,
            "t4-maxctx" => 0.90,
            "muse-glimmer-30b" => 0.82,
            _ => 0.68,
        };
        let vram_bar = mini_bar(vram_ratio, 10);

        let marker = if selected { "▸ " } else { "  " };
        let ngram_short = if is_image {
            "SDXL Web UI + TUI"
        } else if preset.ngram.trim().is_empty() {
            "single-shard"
        } else if preset.ngram.contains("Q8_0") {
            "ngram-Q8_0 (21.8G)"
        } else {
            "ngram-IQ4_NL (11.5G)"
        };
        let meta_line = if is_image {
            format!("{} • 1024×1024 • FP16", preset.gpu)
        } else {
            format!("{} • {}K • np {}", preset.gpu, preset.ctx / 1024, preset.np)
        };

        let lang = app.config.language;
        let body = vec![
            Line::from(vec![
                Span::styled(format!("{marker}{icon} {}", preset.name), title_style),
            ]),
            Line::from(Span::styled(
                format!("[{}]", preset_badge(lang, &preset.id, &preset.badge)),
                Style::default().fg(badge_color).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(meta_line, Style::default().fg(Color::White))),
            Line::from(Span::styled(ngram_short, Style::default().fg(Color::Gray))),
            Line::from(Span::styled(
                preset_speed(lang, &preset.id, &preset.expected_speed),
                Style::default().fg(Color::Green),
            )),
            Line::from(vec![
                Span::styled(
                    format!("{vram_bar} "),
                    Style::default().fg(if is_image { Color::Magenta } else { Color::Cyan }),
                ),
                Span::styled(
                    format!("{:.0}%", vram_ratio * 100.0),
                    Style::default().fg(Color::DarkGray),
                ),
            ]),
        ];

        let block = Block::default()
            .borders(Borders::ALL)
            .border_type(border_type)
            .border_style(Style::default().fg(border_color))
            .title(if selected {
                lang.pick(" ✦ ВЫБРАНО ", " ✦ SELECTED ")
            } else {
                ""
            });
        f.render_widget(
            Paragraph::new(body).block(block).wrap(Wrap { trim: true }),
            card_areas[i],
        );
    }
}

fn render_bottom_row(f: &mut Frame, app: &App, area: Rect) {
    let bottom = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(30), Constraint::Length(26)])
        .split(area);

    let lang = app.config.language;
    let p = app.config.active_preset();
    let is_image = p.kind == PresetKind::Image;

    let bin_source = if !app.config.server_binary_url.trim().is_empty() {
        format!("URL ({})", app.config.server_binary_url)
    } else if !app.config.server_binary_path.trim().is_empty() {
        match lang {
            Language::Ru => format!("Локальный ({})", app.config.server_binary_path),
            Language::En => format!("Local ({})", app.config.server_binary_path),
        }
    } else {
        lang.pick(
            "Не настроено (нажми [e], чтобы указать URL или путь)",
            "Not configured (press [e] to set URL or path)",
        )
        .into()
    };

    let desc = preset_description(lang, &p.id, &p.description);
    let detail_lines = if is_image {
        vec![
            Line::from(vec![
                Span::styled(lang.pick("  Режим  : ", "  Mode   : "), Style::default().fg(Color::DarkGray)),
                Span::styled(
                    lang.pick(
                        "Студия изображений (TUI + Web UI)",
                        "Image Studio (Native TUI + Web UI)",
                    ),
                    Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD),
                ),
            ]),
            Line::from(vec![
                Span::styled(lang.pick("  Модель : ", "  Model  : "), Style::default().fg(Color::DarkGray)),
                Span::styled(&p.repo, Style::default().fg(Color::White)),
            ]),
            Line::from(vec![
                Span::styled(lang.pick("  Папка  : ", "  Output : "), Style::default().fg(Color::DarkGray)),
                Span::styled("~/Pictures/colab-llm/", Style::default().fg(Color::Cyan)),
            ]),
            Line::from(vec![
                Span::styled(lang.pick("  Статус : ", "  Live   : "), Style::default().fg(Color::DarkGray)),
                Span::styled(
                    app.base_url.as_deref().unwrap_or(lang.pick(
                        "ещё не запущено — нажми [Enter] для запуска",
                        "not started yet — press [Enter] to launch",
                    )),
                    Style::default().fg(if app.base_url.is_some() {
                        Color::Green
                    } else {
                        Color::DarkGray
                    }),
                ),
            ]),
            Line::from(""),
            Line::from(Span::styled(
                format!("  {desc}"),
                Style::default().fg(Color::Gray),
            )),
        ]
    } else {
        vec![
            Line::from(vec![
                Span::styled(lang.pick("  Модель : ", "  Model  : "), Style::default().fg(Color::DarkGray)),
                Span::styled(&p.repo, Style::default().fg(Color::White)),
            ]),
            Line::from(vec![
                Span::styled(lang.pick("  Шард   : ", "  Shard  : "), Style::default().fg(Color::DarkGray)),
                Span::styled(
                    if p.shard1.is_empty() { "—" } else { &p.shard1 },
                    Style::default().fg(Color::Gray),
                ),
            ]),
            Line::from(vec![
                Span::styled("  KV     : ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    format!(
                        "{}  │  unified: {}  │  alias: {}",
                        p.kv_cache,
                        lang.on_off(p.kv_unified),
                        p.alias
                    ),
                    Style::default().fg(Color::Cyan),
                ),
            ]),
            Line::from(vec![
                Span::styled(lang.pick("  Бинарь : ", "  Binary : "), Style::default().fg(Color::DarkGray)),
                Span::styled(bin_source, Style::default().fg(Color::Gray)),
            ]),
            Line::from(vec![
                Span::styled("  pi     : ", Style::default().fg(Color::DarkGray)),
                Span::styled(
                    if app.config.auto_update_pi {
                        lang.pick("автонастройка при деплое", "auto-configure on deploy")
                    } else {
                        lang.pick("выключено", "disabled")
                    },
                    Style::default().fg(if app.config.auto_update_pi {
                        Color::Green
                    } else {
                        Color::DarkGray
                    }),
                ),
            ]),
            Line::from(""),
            Line::from(Span::styled(
                format!("  {desc}"),
                Style::default().fg(Color::Gray),
            )),
        ]
    };

    let summary_title = if app.base_url.is_some() {
        lang.pick(" Сводка запуска  ● URL СОХРАНЁН ", " Launch Summary  ● LIVE URL SAVED ")
    } else {
        lang.pick(" Сводка запуска ", " Launch Summary ")
    };
    let details_block = Block::default()
        .title(summary_title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(if app.base_url.is_some() {
            Color::Green
        } else {
            Color::DarkGray
        }));
    f.render_widget(
        Paragraph::new(detail_lines)
            .block(details_block)
            .wrap(Wrap { trim: true }),
        bottom[0],
    );

    // Animated Launch Pad
    let rocket = art::ROCKET_FRAMES[(app.tick as usize / 3) % art::ROCKET_FRAMES.len()];
    let mut r_lines = Vec::new();
    for (i, s) in rocket.iter().enumerate() {
        let color = if i >= 6 {
            if (app.tick / 2).is_multiple_of(2) { Color::Yellow } else { Color::Red }
        } else if is_image {
            Color::Magenta
        } else {
            Color::Cyan
        };
        r_lines.push(Line::from(Span::styled(
            *s,
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        )));
    }
    r_lines.push(Line::from(""));
    let cta = if is_image && app.base_url.is_some() {
        lang.pick("[i] Открыть студию", "[i] Open Studio")
    } else {
        lang.pick("Enter → Запуск!", "Enter → Launch!")
    };
    r_lines.push(Line::from(Span::styled(
        cta,
        Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
    )));
    let rocket_block = Block::default()
        .title(if is_image && app.base_url.is_some() {
            lang.pick(" Студия готова ", " Studio Ready ")
        } else {
            lang.pick(" Готово ", " Ready ")
        })
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(if is_image && app.base_url.is_some() {
            Color::Magenta
        } else {
            Color::Green
        }));
    f.render_widget(
        Paragraph::new(r_lines)
            .block(rocket_block)
            .alignment(Alignment::Center),
        bottom[1],
    );
}
