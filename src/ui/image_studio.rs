use crate::app::App;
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
        "-1 (random)".into()
    } else {
        st.seed.to_string()
    };

    let mut chip_spans = vec![Span::styled(
        if st.focus == 6 { "▸ Quality     " } else { "  Quality     " },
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
            .map(|t| format!("{}s ago", t.elapsed().as_secs()))
            .unwrap_or_else(|| "now".into());
        format!(
            "● Keep-Alive: {} (ping {ago})  •  VRAM {:.1}/{:.1} GiB",
            if app.config.keep_alive { "ON" } else { "OFF" },
            m.vram_used_mb as f64 / 1024.0,
            m.vram_total_mb as f64 / 1024.0
        )
    } else {
        format!(
            "● Keep-Alive: {} (every {}s)",
            if app.config.keep_alive { "ON" } else { "OFF" },
            app.config.keep_alive_secs
        )
    };

    let lines = vec![
        field_line(0, "Prompt", prompt_val, st.focus == 0 && st.editing),
        Line::from(""),
        field_line(1, "Negative", neg_val, st.focus == 1 && st.editing),
        Line::from(""),
        field_line(
            2,
            "Ratio",
            format!("◀ {}  ({w}×{h}) ▶", st.ratio_label()),
            false,
        ),
        field_line(3, "Steps", format!("◀ {} ▶", st.steps), false),
        field_line(4, "CFG", format!("◀ {:.1} ▶", st.cfg), false),
        field_line(5, "Seed", seed_val, st.focus == 5 && st.editing),
        Line::from(""),
        Line::from(chip_spans),
        Line::from(""),
        Line::from(Span::styled(
            if st.generating {
                format!("  {} Generating... please wait", art::spinner(app.tick))
            } else {
                "  Press [g] to Generate Image   •   [o] Open latest PNG".into()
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
        .title(format!(" Image Studio — {} ", app.config.active_preset().name))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    f.render_widget(Paragraph::new(lines).block(block).wrap(Wrap { trim: false }), area);
}

fn render_preview_and_gallery(f: &mut Frame, app: &App, area: Rect) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(12), Constraint::Min(6)])
        .split(area);

    let st = &app.studio;
    let status_lines = if st.generating {
        let elapsed = st
            .gen_started
            .map(|t| format!("{:.1}s", t.elapsed().as_secs_f32()))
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
            format!("Rendering on Tesla T4... {elapsed}"),
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )));
        lines
    } else if let Some(ref err) = st.last_error {
        vec![
            Line::from(""),
            Line::from(Span::styled(
                "Generation failed:",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(err.clone(), Style::default().fg(Color::Red))),
        ]
    } else if let Some(item) = st.gallery.get(st.gallery_idx) {
        vec![
            Line::from(""),
            Line::from(Span::styled(
                "✓ Image Saved!",
                Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from(Span::styled(
                format!("{}×{}  •  {} steps  •  seed {}", item.width, item.height, item.steps, item.seed),
                Style::default().fg(Color::White),
            )),
            Line::from(Span::styled(
                format!("Time: {:.1}s", item.elapsed_s),
                Style::default().fg(Color::Cyan),
            )),
            Line::from(""),
            Line::from(Span::styled(
                item.path.to_string_lossy().to_string(),
                Style::default().fg(Color::Gray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "[o] open in viewer   •   [y] copy path",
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
                "Ready to generate!",
                Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                "Images are saved to ~/Pictures/colab-llm/",
                Style::default().fg(Color::DarkGray),
            )),
        ]
    };

    let status_block = Block::default()
        .title(" Render Status ")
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
            "  (no images generated yet in this session)",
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
                    " {} {name}  ({:.1}s)",
                    if sel { "▸" } else { " " },
                    item.elapsed_s
                ),
                Style::default()
                    .fg(if sel { Color::Cyan } else { Color::Gray })
                    .add_modifier(if sel { Modifier::BOLD } else { Modifier::empty() }),
            )));
        }
    }

    let gal_block = Block::default()
        .title(format!(" Gallery ({}) ", st.gallery.len()))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    f.render_widget(Paragraph::new(gal_lines).block(gal_block), rows[1]);
}
