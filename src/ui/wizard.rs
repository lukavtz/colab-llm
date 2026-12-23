use crate::app::App;
use crate::ui::art;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

pub const WIZARD_STEPS: usize = 4;

pub fn render(f: &mut Frame, app: &App, area: Rect) {
    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(12),
        ])
        .split(area);

    // Step indicator bar
    let step_labels = ["1. Welcome", "2. Preset", "3. Binary", "4. Finish"];
    let mut bar_spans = vec![Span::raw("  ")];
    for (i, label) in step_labels.iter().enumerate() {
        let style = if i == app.wizard_step {
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
        } else if i < app.wizard_step {
            Style::default().fg(Color::Green)
        } else {
            Style::default().fg(Color::DarkGray)
        };
        let icon = if i < app.wizard_step {
            "✓ "
        } else if i == app.wizard_step {
            "▸ "
        } else {
            "○ "
        };
        bar_spans.push(Span::styled(format!("{icon}{label}    "), style));
    }
    let bar_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));
    f.render_widget(
        Paragraph::new(Line::from(bar_spans)).block(bar_block).alignment(Alignment::Center),
        outer[0],
    );

    let card_block = Block::default()
        .title(format!(
            " First-Run Setup Wizard  [{}/{}] ",
            app.wizard_step + 1,
            WIZARD_STEPS
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));
    let inner = card_block.inner(outer[1]);
    f.render_widget(card_block, outer[1]);

    match app.wizard_step {
        0 => render_step_welcome(f, app, inner),
        1 => render_step_preset(f, app, inner),
        2 => render_step_binary(f, app, inner),
        _ => render_step_finish(f, app, inner),
    }
}

fn render_step_welcome(f: &mut Frame, app: &App, area: Rect) {
    let rocket = art::ROCKET_FRAMES[(app.tick as usize / 3) % art::ROCKET_FRAMES.len()];
    let mut lines = vec![Line::from("")];
    for l in rocket {
        lines.push(Line::from(Span::styled(
            *l,
            Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
        )));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "Welcome to colab-llm!",
        Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(Span::styled(
        "Quick 30-second setup. Everything is saved locally in ~/.config/colab-llm/config.toml.",
        Style::default().fg(Color::Gray),
    )));
    lines.push(Line::from(""));

    let sess_display = if app.wizard_editing {
        format!("{}█", app.wizard_buf)
    } else {
        app.config.session_name.clone()
    };
    lines.push(Line::from(vec![
        Span::styled("Colab session name:  ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            sess_display,
            Style::default()
                .fg(if app.wizard_editing { Color::Yellow } else { Color::White })
                .add_modifier(Modifier::BOLD),
        ),
    ]));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "[e] edit session name   •   [Enter] next step",
        Style::default().fg(Color::DarkGray),
    )));

    f.render_widget(Paragraph::new(lines).alignment(Alignment::Center).wrap(Wrap { trim: true }), area);
}

fn render_step_preset(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(7), Constraint::Length(2)])
        .split(area);

    f.render_widget(
        Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "Pick your default Google Colab preset (switch anytime with ←/→ on Home):",
                Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
            )),
        ])
        .alignment(Alignment::Center),
        chunks[0],
    );

    let presets = &app.config.presets;
    let cons: Vec<Constraint> = presets
        .iter()
        .map(|_| Constraint::Ratio(1, presets.len().max(1) as u32))
        .collect();
    let cols = Layout::default().direction(Direction::Horizontal).constraints(cons).split(chunks[1]);

    for (i, p) in presets.iter().enumerate() {
        let sel = i == app.config.selected_preset;
        let b = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(if sel { Color::Cyan } else { Color::DarkGray }))
            .title(if sel { " SELECTED " } else { "" });
        let body = vec![
            Line::from(Span::styled(
                format!("{}{}", if sel { "▸ " } else { "  " }, p.name),
                Style::default().fg(if sel { Color::Cyan } else { Color::Gray }).add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                format!("[{}]", p.badge),
                Style::default().fg(Color::Yellow),
            )),
            Line::from(Span::styled(
                format!("{} • ctx {}K • np {}", p.gpu, p.ctx / 1024, p.np),
                Style::default().fg(Color::White),
            )),
            Line::from(Span::styled(p.expected_speed.clone(), Style::default().fg(Color::Green))),
        ];
        f.render_widget(Paragraph::new(body).block(b).wrap(Wrap { trim: true }), cols[i]);
    }

    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "[←/→] choose preset   •   [Enter] next step   •   [Esc] back",
            Style::default().fg(Color::DarkGray),
        )))
        .alignment(Alignment::Center),
        chunks[2],
    );
}

fn render_step_binary(f: &mut Frame, app: &App, area: Rect) {
    let url_val = if app.wizard_editing {
        format!("{}█", app.wizard_buf)
    } else if app.config.server_binary_url.trim().is_empty() {
        "(not set — will upload local file)".into()
    } else {
        app.config.server_binary_url.clone()
    };
    let local_status = if !app.config.server_binary_path.trim().is_empty() {
        format!("✓ Found: {}", app.config.server_binary_path)
    } else {
        "✗ Not found locally (set URL below or put llama-server next to app)".into()
    };

    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            "How should Colab VM get llama-server?",
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Local binary : ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                local_status,
                Style::default().fg(if app.config.server_binary_path.is_empty() {
                    Color::Yellow
                } else {
                    Color::Green
                }),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Download URL : ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                url_val,
                Style::default().fg(if app.wizard_editing { Color::Yellow } else { Color::Cyan }),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "  Tip: Hosting llama-server on GitHub Releases lets Colab download it in ~2 seconds!",
            Style::default().fg(Color::Gray),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  [e] edit URL   •   [Enter] next step   •   [Esc] back",
            Style::default().fg(Color::DarkGray),
        )),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), area);
}

fn render_step_finish(f: &mut Frame, app: &App, area: Rect) {
    let pi_found = crate::clients::pi::is_pi_installed();
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            "  All set! Review integrations & API key:",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("  [p] Auto-update pi : ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!(
                    "{}  ({})",
                    if app.config.auto_update_pi { "ON" } else { "OFF" },
                    if pi_found { "pi detected" } else { "pi not found" }
                ),
                Style::default().fg(if app.config.auto_update_pi { Color::Green } else { Color::Yellow }),
            ),
        ]),
        Line::from(vec![
            Span::styled("  [w] Keep-Alive     : ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                if app.config.keep_alive { "ON (prevents Colab idle timeout)" } else { "OFF" },
                Style::default().fg(if app.config.keep_alive { Color::Green } else { Color::Yellow }),
            ),
        ]),
        Line::from(vec![
            Span::styled("  [g] API Key        : ", Style::default().fg(Color::DarkGray)),
            Span::styled(&app.config.api_key, Style::default().fg(Color::Yellow)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Preset : ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!(
                    "{} ({}, ctx {}K, np {})",
                    app.config.active_preset().name,
                    app.config.active_preset().gpu,
                    app.config.active_preset().ctx / 1024,
                    app.config.active_preset().np
                ),
                Style::default().fg(Color::Cyan),
            ),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "  [Enter] Save & go to Home   •   [Esc] back",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )),
    ];
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), area);
}
