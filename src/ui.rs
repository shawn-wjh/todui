//! Rendering. The look is driven by a [`Skin`] (palette + visual style); colors
//! come from the active theme, the style controls borders/selection/header.

use chrono::Local;
use ratatui::layout::{Constraint, Direction, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style as RStyle};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, List, ListItem, ListState, Paragraph};
use ratatui::Frame;

use crate::app::App;
use crate::date::{humanize, humanize_past};
use crate::model::Priority;
use crate::theme::{Border, Header, Selection, Skin};

const FOOTER_HINT: &str = "j/; group  k/l move  ⏎ done  type=search  ^N new  ^E edit  \
^P prio  ^D due  ^X del  ^T/^R/^W group  ^H done-toggle  ^Q quit";

pub fn draw(f: &mut Frame, app: &App, skin: &Skin) {
    let p = &skin.palette;
    let area = f.area();

    // base background fill
    if let Some(bg) = p.bg {
        f.render_widget(Block::default().style(RStyle::default().bg(bg)), area);
    }

    // optional outer panel
    let inner = if skin.style.border != Border::None {
        let bt = match skin.style.border {
            Border::Rounded => BorderType::Rounded,
            Border::Thick => BorderType::Thick,
            _ => BorderType::Plain,
        };
        let mut block = Block::bordered()
            .border_type(bt)
            .border_style(RStyle::default().fg(p.accent))
            .title(Span::styled(
                " todui ",
                RStyle::default().fg(p.accent).add_modifier(Modifier::BOLD),
            ));
        if skin.style.fill {
            block = block.style(RStyle::default().bg(p.surface));
        }
        let inner = block.inner(area);
        f.render_widget(block, area);
        inner
    } else {
        if skin.style.fill {
            f.render_widget(Block::default().style(RStyle::default().bg(p.surface)), area);
        }
        area
    };

    let inner = if skin.style.pad { inset(inner, 1, 0) } else { inner };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // tabs
            Constraint::Length(1), // rule
            Constraint::Min(1),    // list
            Constraint::Length(1), // footer
        ])
        .split(inner);

    draw_tabs(f, app, skin, chunks[0]);
    draw_rule(f, skin, chunks[1]);
    draw_list(f, app, skin, chunks[2]);
    draw_footer(f, app, skin, chunks[3]);
}

fn inset(r: Rect, h: u16, v: u16) -> Rect {
    Rect {
        x: r.x + h,
        y: r.y + v,
        width: r.width.saturating_sub(h * 2),
        height: r.height.saturating_sub(v * 2),
    }
}

fn draw_tabs(f: &mut Frame, app: &App, skin: &Skin, area: Rect) {
    let p = &skin.palette;
    let mut spans: Vec<Span> = Vec::new();
    for (i, g) in app.state.groups.iter().enumerate() {
        let open = g.tasks.iter().filter(|t| !t.done).count();
        let active = i == app.group_idx;
        let label = format!(" {} ({}) ", g.name, open);
        let style = match (active, skin.style.header) {
            (true, Header::Pill) => RStyle::default()
                .fg(p.bg.unwrap_or(Color::Black))
                .bg(p.accent)
                .add_modifier(Modifier::BOLD),
            (true, Header::Accent) => RStyle::default()
                .fg(p.accent)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            (true, Header::Plain) => RStyle::default()
                .fg(p.highlight)
                .add_modifier(Modifier::BOLD | Modifier::REVERSED),
            (false, _) => RStyle::default().fg(p.dim),
        };
        spans.push(Span::styled(label, style));
        spans.push(Span::raw(" "));
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);

    // right-aligned status flags
    let mut flags: Vec<Span> = Vec::new();
    if !app.search.is_empty() {
        flags.push(Span::styled(
            format!("/{}", app.search),
            RStyle::default().fg(p.accent),
        ));
    }
    if !app.state.show_completed {
        if !flags.is_empty() {
            flags.push(Span::raw("  "));
        }
        flags.push(Span::styled("hiding done", RStyle::default().fg(p.dim)));
    }
    if !flags.is_empty() {
        let line = Line::from(flags);
        let w = line.width() as u16;
        if w + 1 < area.width {
            let r = Rect::new(area.x + area.width - w, area.y, w, 1);
            f.render_widget(Paragraph::new(line), r);
        }
    }
}

fn draw_rule(f: &mut Frame, skin: &Skin, area: Rect) {
    let line = "─".repeat(area.width as usize);
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            line,
            RStyle::default().fg(skin.palette.dim),
        ))),
        area,
    );
}

fn draw_list(f: &mut Frame, app: &App, skin: &Skin, area: Rect) {
    let p = &skin.palette;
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
        f.render_widget(
            Paragraph::new(Span::styled(msg, RStyle::default().fg(p.dim))),
            area,
        );
        return;
    }

    let gutter = if skin.style.selection == Selection::Bar { 2 } else { 0 };

    let items: Vec<ListItem> = view
        .iter()
        .enumerate()
        .map(|(row, &i)| build_row(&g.tasks[i], row == app.sel, skin, today, width, gutter))
        .collect();

    let list = List::new(items);
    let mut st = ListState::default();
    st.select(Some(app.sel));
    f.render_stateful_widget(list, area, &mut st);
}

#[allow(clippy::too_many_arguments)]
fn build_row(
    t: &crate::model::Task,
    selected: bool,
    skin: &Skin,
    today: chrono::NaiveDate,
    width: usize,
    gutter: usize,
) -> ListItem<'static> {
    let p = &skin.palette;
    let dim = RStyle::default().fg(p.dim);

    // ---- left: checkbox + priority tag + text ----
    let check = if t.done { "[x] " } else { "[ ] " };
    let check_style = if t.done {
        RStyle::default().fg(p.success)
    } else {
        RStyle::default().fg(p.dim)
    };
    let tag = Priority::tag(t.priority);
    let tag_style = match t.priority {
        Some(Priority::Xhigh) => RStyle::default().fg(p.urgent).add_modifier(Modifier::BOLD),
        Some(Priority::High) => RStyle::default().fg(p.warn).add_modifier(Modifier::BOLD),
        Some(Priority::Low) => RStyle::default().fg(p.dim),
        None => RStyle::default(),
    };
    let text_style = if t.done {
        dim.add_modifier(Modifier::CROSSED_OUT)
    } else {
        RStyle::default().fg(p.fg)
    };

    // ---- right: due + added/completed meta ----
    let mut right: Vec<(String, RStyle)> = Vec::new();
    if !t.done {
        if let Some(d) = t.due_date() {
            let delta = (d - today).num_days();
            let style = if delta < 0 {
                RStyle::default().fg(p.urgent).add_modifier(Modifier::BOLD)
            } else if delta <= 1 {
                RStyle::default().fg(p.warn)
            } else {
                dim
            };
            right.push((format!("due {}", humanize(d, today)), style));
        }
        if let Some(d) = t.created_date() {
            right.push((format!("added {}", humanize_past(d, today)), dim));
        }
    } else if let Some(d) = t.completed_date() {
        right.push((
            format!("done {}", humanize_past(d, today)),
            RStyle::default().fg(p.success).add_modifier(Modifier::DIM),
        ));
    }

    let right_len: usize = right
        .iter()
        .map(|(s, _)| s.chars().count())
        .sum::<usize>()
        + right.len().saturating_sub(1) * 3; // "   " separators

    let prefix_len = gutter + check.chars().count() + tag.chars().count() + 1;
    let text_room = width
        .saturating_sub(prefix_len)
        .saturating_sub(if right_len > 0 { right_len + 1 } else { 0 })
        .max(1);
    let text: String = t.text.chars().take(text_room).collect();
    let used = prefix_len + text.chars().count();
    let pad = width.saturating_sub(used).saturating_sub(right_len);

    // ---- assemble spans ----
    let mut spans: Vec<Span> = Vec::new();

    // selection gutter (bar style)
    if gutter > 0 {
        if selected {
            spans.push(Span::styled(
                "▌ ",
                RStyle::default().fg(p.accent).add_modifier(Modifier::BOLD),
            ));
        } else {
            spans.push(Span::raw("  "));
        }
    }
    spans.push(Span::styled(check.to_string(), check_style));
    spans.push(Span::styled(tag.to_string(), tag_style));
    spans.push(Span::raw(" "));
    spans.push(Span::styled(text, text_style));
    if right_len > 0 {
        spans.push(Span::raw(" ".repeat(pad)));
        for (idx, (s, style)) in right.iter().enumerate() {
            if idx > 0 {
                spans.push(Span::raw("   "));
            }
            spans.push(Span::styled(s.clone(), *style));
        }
    }

    // selection styling that wraps the whole row
    if selected {
        match skin.style.selection {
            Selection::Reverse => {
                for s in &mut spans {
                    s.style = s.style.add_modifier(Modifier::REVERSED);
                }
            }
            Selection::Block => {
                for s in &mut spans {
                    s.style = s.style.bg(p.sel_bg);
                    if s.style.fg.is_none() {
                        s.style = s.style.fg(p.sel_fg);
                    }
                }
            }
            Selection::Bar => {}
        }
    }

    ListItem::new(Line::from(spans))
}

fn draw_footer(f: &mut Frame, app: &App, skin: &Skin, area: Rect) {
    let p = &skin.palette;
    match &app.input {
        Some(input) => {
            let prompt = format!("{} ", input.label);
            let line = Line::from(vec![
                Span::styled(
                    prompt.clone(),
                    RStyle::default().fg(p.accent).add_modifier(Modifier::BOLD),
                ),
                Span::styled(input.text(), RStyle::default().fg(p.fg)),
            ]);
            f.render_widget(Paragraph::new(line), area);
            let cx = area.x + (prompt.chars().count() + input.cursor()) as u16;
            if cx < area.x + area.width {
                f.set_cursor_position(Position::new(cx, area.y));
            }
        }
        None => {
            let (text, style) = if !app.message.is_empty() {
                (app.message.clone(), RStyle::default().fg(p.warn))
            } else {
                (FOOTER_HINT.to_string(), RStyle::default().fg(p.dim))
            };
            f.render_widget(Paragraph::new(Span::styled(text, style)), area);
        }
    }
}
