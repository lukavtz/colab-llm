use crate::app::App;
use crate::i18n::Language;
use crate::image_studio::QUALITY_CHIPS;
use crate::ui::art;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

pub const STUDIO_FIELDS: usize = 7;

pub fn render(f: &mut Frame, app: &App, area: Rect) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(56), Constraint::Percentage(44)])
        .split(area);

    render_controls(f, app, cols[0]);
    render_preview_and_gallery(f, app, cols[1]);
}

fn render_controls(f: &mut Frame, app: &App, area: Rect) {
    let lang = app.config.language;
    let st = &app.studio;
    let (w, h) = st.resolution();

    let field_line = |idx: usize, label: &str, value: String, is_editing: bool| {
        let sel = st.focus == idx;
        let ptr = if sel { "▸ " } else { "  " };
        let lstyle = if sel {
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Gray)
        };
        let vstyle = if is_editing {
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else if sel {
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        Line::from(vec![
            Span::styled(format!("{ptr}{label:<11} "), lstyle),
            Span::styled(value, vstyle),
        ])
    };

    let prompt_val = if st.focus == 0 && st.editing {
        format!("{}█", st.edit_buf)
    } else {
        st.prompt.clone()
    };
    let neg_val = if st.focus == 1 && st.editing {
        format!("{}█", st.edit_buf)
    } else {
        st.negative.clone()
    };
    let seed_val = if st.focus == 5 && st.editing {
        format!("{}█", st.edit_buf)
    } else if st.seed < 0 {
        lang.pick("-1 (случайный)", "-1 (random)").into()
    } else {
        st.seed.to_string()
    };

    let q_label = lang.pick("Качество", "Quality");
    let mut chip_spans = vec![Span::styled(
        if st.focus == 6 {
            format!("▸ {q_label:<11} ")
        } else {
            format!("  {q_label:<11} ")
        },
        Style::default()
            .fg(if st.focus == 6 { Color::Cyan } else { Color::Gray })
            .add_modifier(if st.focus == 6 { Modifier::BOLD } else { Modifier::empty() }),
    )];
    for (i, (label, _)) in QUALITY_CHIPS.iter().enumerate() {
        let active = st.chips[i];
        chip_spans.push(Span::styled(
            format!("[{} {label}] ", if active { "x" } else { " " }),
            Style::default().fg(if active { Color::Green } else { Color::DarkGray }),
        ));
    }

    let ping_line = if let Some(ref m) = app.metrics {
        let ago = app
            .last_poll
            .map(|t| match lang {
                Language::Ru => format!("{}с назад", t.elapsed().as_secs()),
                Language::En => format!("{}s ago", t.elapsed().as_secs()),
            })
            .unwrap_or_else(|| lang.pick("сейчас", "now").into());
        match lang {
            Language::Ru => format!(
                "● Keep-Alive: {} (пинг {ago})  •  VRAM {:.1}/{:.1} GiB",
                lang.on_off(app.config.keep_alive),
                m.vram_used_mb as f64 / 1024.0,
                m.vram_total_mb as f64 / 1024.0
            ),
            Language::En => format!(
                "● Keep-Alive: {} (ping {ago})  •  VRAM {:.1}/{:.1} GiB",
                lang.on_off(app.config.keep_alive),
                m.vram_used_mb as f64 / 1024.0,
                m.vram_total_mb as f64 / 1024.0
            ),
        }
    } else {
        match lang {
            Language::Ru => format!(
                "● Keep-Alive: {} (каждые {}с)",
                lang.on_off(app.config.keep_alive),
                app.config.keep_alive_secs
            ),
            Language::En => format!(
                "● Keep-Alive: {} (every {}s)",
                lang.on_off(app.config.keep_alive),
                app.config.keep_alive_secs
            ),
        }
    };

    let lines = vec![
        field_line(0, lang.pick("Промпт", "Prompt"), prompt_val, st.focus == 0 && st.editing),
        Line::from(""),
        field_line(1, lang.pick("Негатив", "Negative"), neg_val, st.focus == 1 && st.editing),
        Line::from(""),
        field_line(
            2,
            lang.pick("Формат", "Ratio"),
            format!("◀ {}  ({w}×{h}) ▶", st.ratio_label()),
            false,
        ),
        field_line(3, lang.pick("Шаги", "Steps"), format!("◀ {} ▶", st.steps), false),
        field_line(4, "CFG", format!("◀ {:.1} ▶", st.cfg), false),
        field_line(5, "Seed", seed_val, st.focus == 5 && st.editing),
        Line::from(""),
        Line::from(chip_spans),
        Line::from(""),
        Line::from(Span::styled(
            if st.generating {
                format!(
                    "  {} {}",
                    art::spinner(app.tick),
                    lang.pick("Генерирую... подожди", "Generating... please wait")
                )
            } else {
                lang.pick(
                    "  Жми [g] чтобы сгенерировать   •   [o] открыть последний PNG",
                    "  Press [g] to Generate Image   •   [o] Open latest PNG",
                )
                .into()
            },
            Style::default()
                .fg(if st.generating { Color::Yellow } else { Color::Green })
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(Span::styled(
            format!("  {ping_line}"),
            Style::default().fg(if app.config.keep_alive { Color::Cyan } else { Color::Red }),
        )),
    ];

    let block = Block::default()
        .title(format!(
            " {} — {} ",
            lang.pick("Студия изображений", "Image Studio"),
            app.config.active_preset().name
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    f.render_widget(Paragraph::new(lines).block(block).wrap(Wrap { trim: false }), area);
}

fn render_preview_and_gallery(f: &mut Frame, app: &App, area: Rect) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(12), Constraint::Min(6)])
        .split(area);

    let lang = app.config.language;
    let st = &app.studio;
    let status_lines = if st.generating {
        let elapsed = st
            .gen_started
            .map(|t| match lang {
                Language::Ru => format!("{:.1}с", t.elapsed().as_secs_f32()),
                Language::En => format!("{:.1}s", t.elapsed().as_secs_f32()),
            })
            .unwrap_or_default();
        let frame = art::ORBIT_FRAMES[(app.tick as usize / 2) % art::ORBIT_FRAMES.len()];
        let mut lines = vec![Line::from("")];
        for l in frame {
            lines.push(Line::from(Span::styled(
                *l,
                Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD),
            )));
        }
        lines.push(Line::from(Span::styled(
            match lang {
                Language::Ru => format!("Рендер на Tesla T4... {elapsed}"),
                Language::En => format!("Rendering on Tesla T4... {elapsed}"),
            },
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )));
        lines
    } else if let Some(ref err) = st.last_error {
        vec![
            Line::from(""),
            Line::from(Span::styled(
                lang.pick("Ошибка генерации:", "Generation failed:"),
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(err.clone(), Style::default().fg(Color::Red))),
        ]
    } else if let Some(item) = st.gallery.get(st.gallery_idx) {
        vec![
            Line::from(""),
            Line::from(Span::styled(
                lang.pick("✓ Картинка сохранена!", "✓ Image Saved!"),
                Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(
                match lang {
                    Language::Ru => format!("{}×{}  •  {} шагов  •  seed {}", item.width, item.height, item.steps, item.seed),
                    Language::En => format!("{}×{}  •  {} steps  •  seed {}", item.width, item.height, item.steps, item.seed),
                },
                Style::default().fg(Color::White),
            )),
            Line::from(Span::styled(
                match lang {
                    Language::Ru => format!("Время: {:.1}с", item.elapsed_s),
                    Language::En => format!("Time: {:.1}s", item.elapsed_s),
                },
                Style::default().fg(Color::Cyan),
            )),
            Line::from(""),
            Line::from(Span::styled(
                item.path.to_string_lossy().to_string(),
                Style::default().fg(Color::Gray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                lang.pick(
                    "[o] открыть в просмотрщике   •   [y] копировать путь",
                    "[o] open in viewer   •   [y] copy path",
                ),
                Style::default().fg(Color::Green),
            )),
        ]
    } else {
        let wave = art::pulse_wave(app.tick, 22);
        vec![
            Line::from(""),
            Line::from(Span::styled(wave, Style::default().fg(Color::Cyan))),
            Line::from(""),
            Line::from(Span::styled(
                lang.pick("Готово к генерации!", "Ready to generate!"),
                Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                lang.pick(
                    "Файлы сохраняются в ~/Pictures/colab-llm/",
                    "Images are saved to ~/Pictures/colab-llm/",
                ),
                Style::default().fg(Color::DarkGray),
            )),
        ]
    };

    let status_block = Block::default()
        .title(lang.pick(" Статус рендера ", " Render Status "))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(if st.generating {
            Color::Yellow
        } else if st.last_error.is_some() {
            Color::Red
        } else {
            Color::Green
        }));
    f.render_widget(
        Paragraph::new(status_lines)
            .block(status_block)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        rows[0],
    );

    let mut gal_lines = Vec::new();
    if st.gallery.is_empty() {
        gal_lines.push(Line::from(Span::styled(
            lang.pick(
                "  (в этой сессии пока нет картинок)",
                "  (no images generated yet in this session)",
            ),
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        for (i, item) in st.gallery.iter().enumerate() {
            let sel = i == st.gallery_idx;
            let name = item
                .path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            gal_lines.push(Line::from(Span::styled(
                format!(
                    " {} {name}  ({:.1}{})",
                    if sel { "▸" } else { " " },
                    item.elapsed_s,
                    lang.pick("с", "s")
                ),
                Style::default()
                    .fg(if sel { Color::Cyan } else { Color::Gray })
                    .add_modifier(if sel { Modifier::BOLD } else { Modifier::empty() }),
            )));
        }
    }

    let gal_block = Block::default()
        .title(format!(
            " {} ({}) ",
            lang.pick("Галерея", "Gallery"),
            st.gallery.len()
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    f.render_widget(Paragraph::new(gal_lines).block(gal_block), rows[1]);
}
