//! Rendering. Colors use the terminal's own 16-color palette, so the app
//! follows whatever theme the terminal is using.

use chrono::Local;
use ratatui::layout::{Constraint, Direction, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListItem, ListState, Paragraph, Tabs};
use ratatui::Frame;

use crate::app::App;
use crate::date::humanize;
use crate::model::Priority;

const FOOTER_HINT: &str = "j/; group  k/l move  ⏎ done  type=search  ^N new  ^E edit  \
^P prio  ^D due  ^X del  ^T/^R/^W group  ^H done-toggle  ^Q quit";

pub fn draw(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // tab bar
            Constraint::Min(1),    // task list
            Constraint::Length(1), // footer / input
        ])
        .split(f.area());

    draw_tabs(f, app, chunks[0]);
    draw_list(f, app, chunks[1]);
    draw_footer(f, app, chunks[2]);
}

fn draw_tabs(f: &mut Frame, app: &App, area: Rect) {
    let titles: Vec<Line> = app
        .state
        .groups
        .iter()
        .map(|g| {
            let open = g.tasks.iter().filter(|t| !t.done).count();
            Line::from(format!(" {} ({}) ", g.name, open))
        })
        .collect();

    let mut spans: Vec<Span> = Vec::new();
    if !app.search.is_empty() {
        spans.push(Span::styled(
            format!("/{}", app.search),
            Style::default().fg(Color::Cyan),
        ));
    }
    if !app.state.show_completed {
        if !spans.is_empty() {
            spans.push(Span::raw("  "));
        }
        spans.push(Span::styled(
            "hiding done",
            Style::default().add_modifier(Modifier::DIM),
        ));
    }

    let tabs = Tabs::new(titles)
        .select(app.group_idx)
        .style(Style::default())
        .highlight_style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD | Modifier::REVERSED),
        )
        .divider("");
    f.render_widget(tabs, area);

    // right-aligned status flags (search / hiding-done)
    if !spans.is_empty() {
        let line = Line::from(spans);
        let w = line.width() as u16;
        if w + 1 < area.width {
            let r = Rect::new(area.x + area.width - w - 1, area.y, w, 1);
            f.render_widget(Paragraph::new(line), r);
        }
    }
}

fn draw_list(f: &mut Frame, app: &App, area: Rect) {
    let today = Local::now().date_naive();
    let view = app.visible_indices();
    let g = app.group();
    let width = area.width as usize;

    if view.is_empty() {
        let msg = if app.search.is_empty() {
            "no tasks — Ctrl+N to add one"
        } else {
            "no matches"
        };
        let p = Paragraph::new(Line::from(Span::styled(
            msg,
            Style::default().add_modifier(Modifier::DIM),
        )));
        f.render_widget(p, area);
        return;
    }

    let items: Vec<ListItem> = view
        .iter()
        .map(|&i| {
            let t = &g.tasks[i];
            let dim = Style::default().add_modifier(Modifier::DIM);

            let check = if t.done { "[x] " } else { "[ ] " };
            let check_style = if t.done {
                Style::default().fg(Color::Green)
            } else {
                Style::default()
            };

            let tag = Priority::tag(t.priority);
            let tag_style = match t.priority {
                Some(Priority::Xhigh) => Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
                Some(Priority::High) => Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
                Some(Priority::Low) => Style::default().fg(Color::Cyan),
                None => Style::default(),
            };

            // due string + its color
            let (due_str, due_style) = match t.due_date() {
                Some(d) => {
                    let s = humanize(d, today);
                    let style = if t.done {
                        dim
                    } else {
                        let delta = (d - today).num_days();
                        if delta < 0 {
                            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)
                        } else if delta <= 1 {
                            Style::default().fg(Color::Yellow)
                        } else {
                            dim
                        }
                    };
                    (s, style)
                }
                None => (String::new(), Style::default()),
            };

            let text_style = if t.done {
                Style::default().fg(Color::Green).add_modifier(Modifier::DIM)
            } else {
                Style::default()
            };

            // Lay out: "[ ] XX text ............ due", right-aligning the due text.
            let prefix_len = check.chars().count() + tag.chars().count() + 1; // +1 space
            let due_len = due_str.chars().count();
            let text_room = width
                .saturating_sub(prefix_len)
                .saturating_sub(if due_len > 0 { due_len + 1 } else { 0 });

            let text: String = t.text.chars().take(text_room.max(1)).collect();
            let used = prefix_len + text.chars().count();
            let pad = width.saturating_sub(used).saturating_sub(due_len);

            let mut spans = vec![
                Span::styled(check, check_style),
                Span::styled(tag, tag_style),
                Span::raw(" "),
                Span::styled(text, text_style),
            ];
            if due_len > 0 {
                spans.push(Span::raw(" ".repeat(pad)));
                spans.push(Span::styled(due_str, due_style));
            }
            ListItem::new(Line::from(spans))
        })
        .collect();

    let list = List::new(items)
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
    let mut st = ListState::default();
    st.select(Some(app.sel));
    f.render_stateful_widget(list, area, &mut st);
}

fn draw_footer(f: &mut Frame, app: &App, area: Rect) {
    match &app.input {
        Some(input) => {
            let prompt = format!("{} ", input.label);
            let line = Line::from(vec![
                Span::styled(prompt.clone(), Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                Span::styled(input.text(), Style::default().fg(Color::Cyan)),
            ]);
            f.render_widget(Paragraph::new(line), area);
            let cx = area.x + (prompt.chars().count() + input.cursor()) as u16;
            if cx < area.x + area.width {
                f.set_cursor_position(Position::new(cx, area.y));
            }
        }
        None => {
            if !app.message.is_empty() {
                let line = Line::from(Span::styled(
                    app.message.clone(),
                    Style::default().fg(Color::Yellow),
                ));
                f.render_widget(Paragraph::new(line), area);
            } else {
                let line = Line::from(Span::styled(
                    FOOTER_HINT,
                    Style::default().add_modifier(Modifier::DIM),
                ));
                f.render_widget(Paragraph::new(line), area);
            }
        }
    }
}
