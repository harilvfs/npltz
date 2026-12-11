use crate::app::App;
use crate::calendar;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, Paragraph};

use super::grid_rule;

pub fn render(frame: &mut Frame, area: Rect, app: &App) {
    frame.render_widget(Clear, area);

    let block = Block::default()
        .title(format!(" {} Year Overview ", app.view_year))
        .title_alignment(Alignment::Center)
        .title_bottom(Line::from(" h/l year · t today · y close ").alignment(Alignment::Center))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(app.theme.primary));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width < 30 || inner.height < 6 {
        let msg = Paragraph::new("Terminal too small")
            .style(Style::default().fg(app.theme.warning))
            .alignment(Alignment::Center);
        frame.render_widget(msg, inner);
        return;
    }

    let gap_x = 2u16;
    let cols = if inner.width >= 6 * 20 + 5 * gap_x {
        6
    } else if inner.width >= 4 * 20 + 3 * gap_x {
        4
    } else {
        3
    };
    let rows = 12u16.div_ceil(cols);
    let gap_y = 0u16;
    let usable_w = inner.width.saturating_sub(gap_x * (cols - 1));
    let usable_h = inner.height.saturating_sub(gap_y * (rows - 1));
    let col_w = usable_w / cols;
    let row_h = usable_h / rows;

    let mut weekdays = [0u32; 12];
    let mut days_in_months = [0u32; 12];
    if let Some(first_wd) = calendar::month_start_weekday(app.view_year, 1) {
        let mut wd = first_wd;
        for m in 0..12 {
            weekdays[m] = wd as u32;
            if let Some(d) = calendar::get_days_in_month(app.view_year, (m + 1) as u32) {
                days_in_months[m] = d;
                wd = (wd + d as usize) % 7;
            }
        }
    } else {
        for m in 1..=12 {
            let idx = (m - 1) as usize;
            weekdays[idx] = calendar::month_start_weekday(app.view_year, m).unwrap_or(0) as u32;
            days_in_months[idx] = calendar::get_days_in_month(app.view_year, m).unwrap_or(0);
        }
    }

    for month in 1u32..=12 {
        let col = ((month - 1) % cols as u32) as u16;
        let row = ((month - 1) / cols as u32) as u16;

        let x = inner.x + col * (col_w + gap_x);
        let y = inner.y + row * (row_h + gap_y);
        let cell_area = Rect { x, y, width: col_w, height: row_h };

        render_mini_month(
            frame,
            cell_area,
            app,
            month,
            weekdays[(month - 1) as usize],
            days_in_months[(month - 1) as usize],
        );
    }
}

fn render_mini_month(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    month: u32,
    start_weekday: u32,
    days_in_month: u32,
) {
    if area.width < 10 || area.height < 2 {
        return;
    }

    let month_names = [
        "Baisakh", "Jestha", "Ashadh", "Shrawan", "Bhadra", "Ashwin", "Kartik", "Mangsir", "Poush",
        "Magh", "Falgun", "Chaitra",
    ];

    let title_style = Style::default().fg(app.theme.primary).add_modifier(Modifier::BOLD);
    let day_style = Style::default().fg(app.theme.fg);
    let sun_style = Style::default().fg(app.theme.warning);
    let sat_style = Style::default().fg(app.theme.error);
    let today_style = app.theme.hl();
    let special_style = if app.theme.plain {
        Style::default().add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
    } else {
        app.theme.badge(app.theme.warning)
    };
    let adjacent_style = Style::default().fg(app.theme.fg).add_modifier(Modifier::DIM);
    let grid_style = Style::default().fg(app.theme.secondary).add_modifier(Modifier::DIM);

    let mut lines: Vec<Line> = Vec::new();

    lines.push(Line::from(Span::styled(
        format!(" {} ", month_names[(month - 1) as usize]),
        title_style,
    )));

    if days_in_month == 0 {
        return;
    }

    let prev_month = if month == 1 { 12 } else { month - 1 };
    let prev_year = if month == 1 { app.view_year - 1 } else { app.view_year };
    let prev_days = if prev_year >= calendar::BS_EPOCH_YEAR {
        calendar::get_days_in_month(prev_year, prev_month).unwrap_or(0)
    } else {
        0
    };
    let next_month = if month == 12 { 1 } else { month + 1 };
    let next_year = if month == 12 { app.view_year + 1 } else { app.view_year };
    let next_days = if next_year <= calendar::BS_MAX_YEAR {
        calendar::get_days_in_month(next_year, next_month).unwrap_or(0)
    } else {
        0
    };

    let weeks = (start_weekday as usize + days_in_month as usize).div_ceil(7);
    let mut week_rows: Vec<Vec<(u32, bool)>> = Vec::with_capacity(weeks);
    for week in 0..weeks {
        let mut cells = Vec::with_capacity(7);
        for col in 0..7 {
            let offset = (week * 7 + col) as i64 - start_weekday as i64 + 1;
            let (day, adjacent) = if offset < 1 {
                if prev_days == 0 { (0, false) } else { ((prev_days as i64 + offset) as u32, true) }
            } else if offset > days_in_month as i64 {
                if next_days == 0 {
                    (0, false)
                } else {
                    ((offset - days_in_month as i64) as u32, true)
                }
            } else {
                (offset as u32, false)
            };
            cells.push((day, adjacent));
        }
        week_rows.push(cells);
    }

    let mut sep = if area.width >= 13 { 1usize } else { 0 };
    let mut cell_w = if sep > 0 { (area.width as usize - 6) / 7 } else { area.width as usize / 7 };
    if cell_w < 2 && area.width >= 14 {
        sep = 0;
        cell_w = area.width as usize / 7;
    }
    let cell_w = cell_w.clamp(1, 3);

    let full_height = 1 + weeks + weeks.saturating_sub(1);
    let show_rules = area.height as usize >= full_height;

    for (week_idx, week) in week_rows.iter().enumerate() {
        if show_rules && week_idx > 0 {
            lines.push(grid_rule(cell_w, sep, grid_style));
        }

        let mut spans = Vec::new();
        for (i, &(day, adjacent)) in week.iter().enumerate() {
            let day_text = if day > 0 { day.to_string() } else { String::new() };
            let is_today = !adjacent
                && day > 0
                && app.today.as_ref().is_some_and(|td| {
                    td.year == app.view_year && td.month == month && td.day == day
                });
            let is_special =
                !adjacent && day > 0 && calendar::special_day(app.view_year, month, day).is_some();

            let style = if is_today {
                today_style
            } else if is_special {
                special_style
            } else if adjacent {
                adjacent_style
            } else if i == 0 {
                sun_style
            } else if i == 6 {
                sat_style
            } else {
                day_style
            };

            if is_today || is_special {
                let len = day_text.len();
                let left_pad = cell_w.saturating_sub(len) / 2;
                let right_pad = cell_w.saturating_sub(left_pad + len);
                if left_pad > 0 {
                    spans.push(Span::raw(" ".repeat(left_pad)));
                }
                if !day_text.is_empty() {
                    spans.push(Span::styled(day_text, style));
                }
                if right_pad > 0 {
                    spans.push(Span::raw(" ".repeat(right_pad)));
                }
            } else {
                spans.push(Span::styled(format!("{:^w$}", day_text, w = cell_w), style));
            }

            if sep > 0 && i < 6 {
                spans.push(Span::styled("\u{2502}", grid_style));
            }
        }

        lines.push(Line::from(spans));
    }

    lines.truncate(area.height as usize);
    let paragraph = Paragraph::new(lines).alignment(Alignment::Center);
    frame.render_widget(paragraph, area);
}
