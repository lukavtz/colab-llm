use crate::app::App;
use crate::i18n::Language;
use crate::ui::art;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Gauge, Paragraph, Wrap};
use ratatui::Frame;

pub fn render(f: &mut Frame, app: &App, area: Rect) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),
            Constraint::Length(9),
            Constraint::Min(6),
        ])
        .split(area);

    let lang = app.config.language;
    // Row 1: Endpoint Card
    let url = app.base_url.as_deref().unwrap_or(lang.pick("(неизвестно)", "(unknown)"));
    let preset = app.config.active_preset();
    let is_image = preset.kind == crate::config::PresetKind::Image;
    let model_meta = if is_image {
        match lang {
            Language::Ru => format!("   ({}  •  TUI-студия + Keep-Alive)", preset.name),
            Language::En => format!("   ({}  •  Native TUI Studio + Keep-Alive)", preset.name),
        }
    } else {
        format!("   ({}  •  ctx {}K  •  np {})", preset.name, preset.ctx / 1024, preset.np)
    };
    let conn_lines = vec![
        Line::from(vec![
            Span::styled(
                if is_image {
                    lang.pick("  Веб-ссылка: ", "  Web Link : ")
                } else {
                    "  Base URL  : "
                },
                Style::default().fg(Color::DarkGray),
            ),
            Span::styled(url, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(vec![
            Span::styled(
                lang.pick("  API-ключ  : ", "  API Key  : "),
                Style::default().fg(Color::DarkGray),
            ),
            Span::styled(&app.config.api_key, Style::default().fg(Color::Yellow)),
        ]),
        Line::from(vec![
            Span::styled(
                lang.pick("  Модель    : ", "  Model    : "),
                Style::default().fg(Color::DarkGray),
            ),
            Span::styled(&preset.alias, Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::styled(model_meta, Style::default().fg(Color::DarkGray)),
        ]),
        Line::from(vec![
            Span::styled("  pi cfg    : ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                if app.pi_updated {
                    lang.pick(
                        "синхронизировано (~/.pi/agent/models.json) — жми [p] для чата",
                        "synced (~/.pi/agent/models.json) — press [p] to chat",
                    )
                } else {
                    lang.pick(
                        "не синхронизировано (жми [r] или открой настройки)",
                        "not synced (press [r] or edit settings)",
                    )
                },
                Style::default().fg(if app.pi_updated { Color::Green } else { Color::DarkGray }),
            ),
        ]),
        Line::from(vec![
            Span::styled("  KeepAlive : ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                if app.config.keep_alive {
                    match lang {
                        Language::Ru => format!("ВКЛ (пинг каждые {}с)", app.config.keep_alive_secs),
                        Language::En => format!("ON (ping every {}s)", app.config.keep_alive_secs),
                    }
                } else {
                    lang.pick(
                        "ВЫКЛ (Colab может отключиться по простою!)",
                        "OFF (Colab may idle-stop!)",
                    )
                    .into()
                },
                Style::default().fg(if app.config.keep_alive { Color::Green } else { Color::Red }),
            ),
        ]),
    ];
    let conn_block = Block::default()
        .title(lang.pick(
            " OpenAI-совместимый API-эндпоинт ",
            " OpenAI-Compatible API Endpoint ",
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Green));
    f.render_widget(Paragraph::new(conn_lines).block(conn_block), rows[0]);

    // Row 2: Gauges & Speed
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(rows[1]);

    let gauge_block = Block::default()
        .title(lang.pick(" Ресурсы железа ", " Hardware Resources "))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let gauge_inner = gauge_block.inner(cols[0]);
    f.render_widget(gauge_block, cols[0]);

    let g_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(2),
            Constraint::Length(1),
            Constraint::Length(2),
        ])
        .split(gauge_inner);

    let (vram_ratio, vram_label, ram_ratio, ram_label, gpu_title) = if let Some(ref m) = app.metrics {
        let vr = if m.vram_total_mb > 0 {
            (m.vram_used_mb as f64 / m.vram_total_mb as f64).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let rr = if m.ram_total_gb > 0.0 {
            (m.ram_used_gb / m.ram_total_gb).clamp(0.0, 1.0)
        } else {
            0.0
        };
        (
            vr,
            format!("{:.1} / {:.1} GiB", m.vram_used_mb as f64 / 1024.0, m.vram_total_mb as f64 / 1024.0),
            rr,
            format!("{:.1} / {:.1} GiB", m.ram_used_gb, m.ram_total_gb),
            m.gpu_name.clone(),
        )
    } else {
        let waiting = lang.pick("ожидание опроса...", "waiting for poll...");
        (0.0, waiting.into(), 0.0, waiting.into(), "GPU".into())
    };

    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            format!(" {gpu_title} VRAM"),
            Style::default().fg(Color::Gray),
        ))),
        g_rows[0],
    );
    f.render_widget(
        Gauge::default()
            .gauge_style(Style::default().fg(if vram_ratio > 0.92 { Color::Yellow } else { Color::Cyan }))
            .ratio(vram_ratio)
            .label(vram_label),
        g_rows[1],
    );
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            lang.pick(" Системная RAM", " System RAM"),
            Style::default().fg(Color::Gray),
        ))),
        g_rows[2],
    );
    f.render_widget(
        Gauge::default()
            .gauge_style(Style::default().fg(Color::Magenta))
            .ratio(ram_ratio)
            .label(ram_label),
        g_rows[3],
    );

    // Performance & Processes
    let mut perf_lines = Vec::new();
    if let Some(ref m) = app.metrics {
        let gen_speed = m
            .last_gen_tps
            .map(|v| match lang {
                Language::Ru => format!("{v:.1} ток/с"),
                Language::En => format!("{v:.1} tok/s"),
            })
            .unwrap_or_else(|| "—".into());
        let pre = m
            .last_prompt_tps
            .map(|v| match lang {
                Language::Ru => format!("{v:.1} ток/с"),
                Language::En => format!("{v:.1} tok/s"),
            })
            .unwrap_or_else(|| "—".into());
        perf_lines.push(Line::from(vec![
            Span::styled(lang.pick("  Скорость  : ", "  Gen Speed : "), Style::default().fg(Color::DarkGray)),
            Span::styled(gen_speed, Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
        ]));
        perf_lines.push(Line::from(vec![
            Span::styled(lang.pick("  Префилл   : ", "  Prefill   : "), Style::default().fg(Color::DarkGray)),
            Span::styled(pre, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        ]));
        perf_lines.push(Line::from(vec![
            Span::styled("  llama     : ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                if m.llama_healthy {
                    format!("OK (PID {})", m.llama_pid.unwrap_or(0))
                } else {
                    lang.pick("УПАЛ", "DOWN").into()
                },
                Style::default().fg(if m.llama_healthy { Color::Green } else { Color::Red }),
            ),
        ]));
        perf_lines.push(Line::from(vec![
            Span::styled(lang.pick("  туннель   : ", "  tunnel    : "), Style::default().fg(Color::DarkGray)),
            Span::styled(
                match m.tunnel_pid {
                    Some(pid) => format!("OK (PID {pid})"),
                    None => lang.pick("УПАЛ", "DOWN").into(),
                },
                Style::default().fg(if m.tunnel_pid.is_some() { Color::Green } else { Color::Red }),
            ),
        ]));
    } else if let Some(ref err) = app.metrics_err {
        perf_lines.push(Line::from(Span::styled(
            match lang {
                Language::Ru => format!("  Ошибка опроса: {err}"),
                Language::En => format!("  Poll err: {err}"),
            },
            Style::default().fg(Color::Red),
        )));
    } else {
        perf_lines.push(Line::from(Span::styled(
            format!(
                "  {} {}",
                art::spinner(app.tick),
                lang.pick("опрос метрик VM...", "polling VM metrics...")
            ),
            Style::default().fg(Color::Yellow),
        )));
    }
    if let Some(last) = app.last_poll {
        perf_lines.push(Line::from(Span::styled(
            match lang {
                Language::Ru => format!("  Посл. пинг: {}с назад", last.elapsed().as_secs()),
                Language::En => format!("  Last ping : {}s ago", last.elapsed().as_secs()),
            },
            Style::default().fg(Color::DarkGray),
        )));
    }
    perf_lines.push(Line::from(Span::styled(
        format!(
            "{}{}",
            lang.pick("  Сигнал    : ", "  Signal    : "),
            art::pulse_wave(app.tick, 14)
        ),
        Style::default().fg(Color::Green),
    )));

    let perf_block = Block::default()
        .title(lang.pick(" Живые метрики ", " Live Metrics "))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    f.render_widget(Paragraph::new(perf_lines).block(perf_block), cols[1]);

    // Row 3: Recent log tail
    let log_height = rows[2].height.saturating_sub(2) as usize;
    let start = app.logs.len().saturating_sub(log_height);
    let log_lines: Vec<Line> = app
        .logs
        .iter()
        .skip(start)
        .map(|l| Line::from(Span::styled(format!(" {l}"), Style::default().fg(Color::Gray))))
        .collect();
    let log_block = Block::default()
        .title(lang.pick(" Журнал активности ", " Activity Log "))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    f.render_widget(
        Paragraph::new(log_lines).block(log_block).wrap(Wrap { trim: false }),
        rows[2],
    );
}
