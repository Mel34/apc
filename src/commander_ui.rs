// Commander UI: host-independent terminal presentation shared by APC, ARC and POT.
// Keep the vendored source identical across the three projects.
// The host owns all input handling, package operations and authorization.
#![allow(dead_code)]

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
    Frame,
};

pub const NC_BLUE: Color = Color::Rgb(0, 0, 170);
pub const NC_CYAN: Color = Color::Rgb(0, 170, 170);
pub const NC_WHITE: Color = Color::Rgb(255, 255, 255);
pub const NC_YELLOW: Color = Color::Rgb(255, 255, 85);
pub const NC_GRAY: Color = Color::Rgb(170, 170, 170);
pub const NC_DARK_GRAY: Color = Color::Rgb(85, 85, 85);
pub const NC_BLACK: Color = Color::Rgb(0, 0, 0);

/// One function-key convention for the Commander family. Apps leave unsupported actions unused.
pub mod keys {
    pub const HELP: u8 = 1;
    pub const ACTION: u8 = 2;
    pub const VIEW: u8 = 3;
    pub const LOCK: u8 = 4;
    pub const UPGRADE: u8 = 5;
    pub const REFRESH: u8 = 6;
    pub const MAINTENANCE: u8 = 7;
    pub const REMOVE_OR_ABORT: u8 = 8;
    pub const SPECIAL: u8 = 9;
    pub const QUIT: u8 = 10;
    pub const fn label(key: u8) -> &'static str {
        match key {
            1 => "F1",
            2 => "F2",
            3 => "F3",
            4 => "F4",
            5 => "F5",
            6 => "F6",
            7 => "F7",
            8 => "F8",
            9 => "F9",
            10 => "F10",
            _ => "",
        }
    }
}

pub fn draw_shortcuts(f: &mut Frame, area: Rect, keys: &[(&str, &str)], compact: bool) {
    let mut spans = Vec::new();
    for (key, label) in keys {
        spans.push(Span::styled(
            format!(" {key} "),
            Style::default()
                .fg(NC_BLACK)
                .bg(NC_CYAN)
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(
            format!("{label} "),
            Style::default().fg(NC_BLACK).bg(NC_GRAY),
        ));
        if !compact {
            spans.push(Span::raw(" "));
        }
    }
    f.render_widget(
        Paragraph::new(Line::from(spans)).style(Style::default().bg(NC_GRAY)),
        area,
    );
}

pub fn dialog_rect(screen: Rect, width: u16, height: u16) -> (Rect, Rect) {
    let w = width.min(screen.width.saturating_sub(4));
    let h = height.min(screen.height.saturating_sub(2));
    let x = (screen.width - w) / 2;
    let y = (screen.height - h) / 2;
    let sx = x.saturating_add(2).min(screen.width);
    let sy = y.saturating_add(1).min(screen.height);
    (
        Rect::new(screen.x.saturating_add(x), screen.y.saturating_add(y), w, h),
        Rect::new(
            screen.x.saturating_add(sx),
            screen.y.saturating_add(sy),
            w.min(screen.width - sx),
            h.min(screen.height - sy),
        ),
    )
}

pub fn draw_dialog_box(f: &mut Frame, width: u16, height: u16) -> Rect {
    let (dialog, shadow) = dialog_rect(f.area(), width, height);
    f.render_widget(
        Block::default().style(Style::default().bg(NC_BLACK)),
        shadow,
    );
    f.render_widget(Clear, dialog);
    dialog
}

pub fn draw_notice(f: &mut Frame, title: &str, msg: &str) {
    let rect = draw_dialog_box(f, 68, 12);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(Color::Red))
        .style(Style::default().bg(NC_BLUE).fg(NC_WHITE))
        .title(Span::styled(
            format!(" [ {title} ] "),
            Style::default().fg(NC_YELLOW),
        ));
    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(msg, Style::default().fg(NC_WHITE))),
        Line::from(""),
        Line::from(Span::styled(
            "[ Press Esc or Enter to close ]",
            Style::default().bg(NC_CYAN).fg(NC_BLACK),
        )),
    ];
    f.render_widget(
        Paragraph::new(lines)
            .block(block)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: false }),
        rect,
    );
}

/// Width counts the bar glyphs only, not the brackets and numeric label.
pub fn progress_bar(percent: u16, width: usize) -> String {
    let percent = percent.min(100);
    let filled = width.saturating_mul(percent as usize) / 100;
    format!(
        "[{}{}] {:>3}%",
        "█".repeat(filled),
        "░".repeat(width - filled),
        percent
    )
}

pub fn scroll_start(cursor: usize, total: usize, visible: usize) -> usize {
    if visible == 0 || total == 0 {
        return 0;
    }
    cursor
        .min(total - 1)
        .saturating_add(1)
        .saturating_sub(visible)
        .min(total.saturating_sub(visible))
}

pub struct UpgradeRow<'a> {
    pub name: &'a str,
    pub current: Option<&'a str>,
    pub target: &'a str,
    /// Only an actual download size; absent for AUR build inputs.
    pub download_bytes: Option<i64>,
    pub new_dependency: bool,
}

fn row_area(area: Rect, row: u16) -> Rect {
    Rect::new(area.x, area.y.saturating_add(row), area.width, 1)
}

fn review_columns(area: Rect, show_sizes: bool) -> Vec<Rect> {
    let widths = if show_sizes && area.width >= 65 {
        vec![
            Constraint::Percentage(36),
            Constraint::Percentage(24),
            Constraint::Percentage(24),
            Constraint::Percentage(16),
        ]
    } else {
        vec![
            Constraint::Percentage(44),
            Constraint::Percentage(28),
            Constraint::Percentage(28),
        ]
    };
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(widths)
        .split(area)
        .to_vec()
}

fn draw_review_cells(f: &mut Frame, area: Rect, cells: &[&str], style: Style, show_sizes: bool) {
    f.render_widget(Block::default().style(style), area);
    for (cell, column) in cells.iter().zip(review_columns(area, show_sizes)) {
        f.render_widget(Paragraph::new(*cell).style(style), column);
    }
}

pub fn draw_upgrade_review(
    f: &mut Frame,
    title: &str,
    rows: &[UpgradeRow<'_>],
    cursor: usize,
    summary: &str,
    current_heading: &str,
    labels: &[&str],
    selected: usize,
) {
    let area = f.area();
    let outer = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(NC_YELLOW))
        .style(Style::default().bg(NC_BLUE).fg(NC_WHITE))
        .title(Span::styled(
            format!(" [ {title} ] "),
            Style::default().fg(NC_YELLOW).add_modifier(Modifier::BOLD),
        ));
    let inner = outer.inner(area);
    f.render_widget(outer, area);
    if inner.height < 3 || inner.width == 0 {
        f.render_widget(
            Paragraph::new("Resize terminal or press Esc").style(Style::default().fg(NC_YELLOW)),
            inner,
        );
        return;
    }
    let detail_height = if inner.height >= 9 { 2 } else { 0 };
    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(detail_height),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(inner);
    let show_sizes = rows.iter().any(|row| row.download_bytes.is_some());
    draw_review_cells(
        f,
        sections[0],
        &["Package", current_heading, "Target", "Download"],
        Style::default()
            .fg(NC_CYAN)
            .bg(NC_BLUE)
            .add_modifier(Modifier::BOLD),
        show_sizes,
    );
    let visible = sections[1].height as usize;
    let start = scroll_start(cursor, rows.len(), visible);
    for (index, row) in rows.iter().enumerate().skip(start).take(visible) {
        let name = if row.new_dependency {
            format!("+ {}", row.name)
        } else {
            row.name.to_owned()
        };
        let size = row
            .download_bytes
            .map(|b| format!("{:.2}M", b.max(0) as f64 / 1048576.0))
            .unwrap_or_default();
        let style = if index == cursor.min(rows.len().saturating_sub(1)) {
            Style::default()
                .fg(NC_BLACK)
                .bg(NC_CYAN)
                .add_modifier(Modifier::BOLD)
        } else if row.new_dependency {
            Style::default()
                .fg(NC_CYAN)
                .bg(NC_BLUE)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(NC_WHITE).bg(NC_BLUE)
        };
        draw_review_cells(
            f,
            row_area(sections[1], (index - start) as u16),
            &[&name, row.current.unwrap_or("—"), row.target, &size],
            style,
            show_sizes,
        );
    }
    if detail_height > 0 {
        if let Some(row) = rows.get(cursor.min(rows.len().saturating_sub(1))) {
            let detail = format!(
                "{}: {} → {}{}",
                row.name,
                row.current.unwrap_or("—"),
                row.target,
                if row.new_dependency {
                    " (new dependency)"
                } else {
                    ""
                }
            );
            f.render_widget(
                Paragraph::new(detail)
                    .wrap(Wrap { trim: false })
                    .style(Style::default().fg(NC_WHITE)),
                sections[2],
            );
        }
    }
    let position = if rows.is_empty() {
        0
    } else {
        cursor.min(rows.len() - 1) + 1
    };
    f.render_widget(
        Paragraph::new(format!("{position}/{} | {summary}", rows.len()))
            .style(Style::default().fg(NC_YELLOW)),
        sections[3],
    );
    let mut actions = Vec::new();
    for (index, label) in labels.iter().enumerate() {
        let style = if index == selected {
            Style::default()
                .fg(NC_BLACK)
                .bg(NC_CYAN)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(NC_BLACK).bg(NC_GRAY)
        };
        actions.push(Span::styled(format!(" {label} "), style));
        actions.push(Span::raw(" "));
    }
    actions.push(Span::styled(
        " ↑↓ Review  ←→ Select  Enter  Esc ",
        Style::default().fg(NC_BLACK).bg(NC_GRAY),
    ));
    f.render_widget(
        Paragraph::new(Line::from(actions)).style(Style::default().bg(NC_GRAY)),
        sections[4],
    );
}

/// The host reports factual row state; the toolkit does not infer whether an operation succeeded.
pub struct OperationRow<'a> {
    pub name: &'a str,
    pub percent: Option<u16>,
    pub status: &'a str,
    pub failed: bool,
    pub complete: bool,
}

pub fn draw_operation_progress(
    f: &mut Frame,
    title: &str,
    overall_label: &str,
    overall: Option<u16>,
    rows: &[OperationRow<'_>],
    active: Option<usize>,
    status: &str,
    summary: &str,
) {
    let area = f.area();
    let outer = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(Style::default().fg(NC_CYAN))
        .style(Style::default().bg(NC_BLUE).fg(NC_WHITE))
        .title(Span::styled(
            format!(" [ {title} ] "),
            Style::default().fg(NC_YELLOW).add_modifier(Modifier::BOLD),
        ));
    let inner = outer.inner(area);
    f.render_widget(outer, area);
    if inner.height < 4 {
        return;
    }
    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(2),
        ])
        .split(inner);
    let mut head = vec![Line::from(Span::styled(
        overall_label,
        Style::default().fg(NC_WHITE).add_modifier(Modifier::BOLD),
    ))];
    if let Some(percent) = overall {
        head.push(Line::from(Span::styled(
            progress_bar(percent, sections[0].width.saturating_sub(8) as usize),
            Style::default().fg(NC_CYAN),
        )));
    }
    f.render_widget(Paragraph::new(head), sections[0]);
    let visible = sections[1].height as usize;
    let start = active
        .map(|idx| scroll_start(idx, rows.len(), visible))
        .unwrap_or(0);
    for (idx, row) in rows.iter().enumerate().skip(start).take(visible) {
        let area = row_area(sections[1], (idx - start) as u16);
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(42), Constraint::Percentage(58)])
            .split(area);
        let style = if row.failed {
            Style::default().fg(Color::Red)
        } else if active == Some(idx) {
            Style::default().fg(NC_YELLOW).add_modifier(Modifier::BOLD)
        } else if row.complete {
            Style::default().fg(NC_CYAN)
        } else {
            Style::default().fg(NC_WHITE)
        };
        f.render_widget(Paragraph::new(row.name).style(style), cols[0]);
        let detail = match row.percent {
            Some(percent) if row.status.is_empty() => {
                progress_bar(percent, cols[1].width.saturating_sub(8) as usize)
            }
            Some(percent) => {
                let available =
                    (cols[1].width as usize).saturating_sub(row.status.chars().count() + 9);
                if available >= 4 {
                    format!("{} {}", row.status, progress_bar(percent, available))
                } else {
                    format!("{} {:>3}%", row.status, percent.min(100))
                }
            }
            None => row.status.to_owned(),
        };
        f.render_widget(Paragraph::new(detail).style(style), cols[1]);
    }
    f.render_widget(
        Paragraph::new(vec![
            Line::from(Span::styled(status, Style::default().fg(NC_YELLOW))),
            Line::from(Span::styled(summary, Style::default().fg(NC_WHITE))),
        ]),
        sections[2],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{backend::TestBackend, Terminal};

    #[test]
    fn shared_function_keys_have_one_label_each() {
        let map = [
            keys::HELP,
            keys::ACTION,
            keys::VIEW,
            keys::LOCK,
            keys::UPGRADE,
            keys::REFRESH,
            keys::MAINTENANCE,
            keys::REMOVE_OR_ABORT,
            keys::SPECIAL,
            keys::QUIT,
        ];
        for (index, key) in map.into_iter().enumerate() {
            assert_eq!(key as usize, index + 1);
            assert_eq!(keys::label(key), format!("F{}", index + 1));
        }
    }

    #[test]
    fn dialog_bounds_and_origin() {
        for width in 0..30 {
            for height in 0..20 {
                let screen = Rect::new(3, 5, width, height);
                let (dialog, shadow) = dialog_rect(screen, 74, 18);
                for rect in [dialog, shadow] {
                    assert!(rect.x >= screen.x && rect.y >= screen.y);
                    assert!(rect.right() <= screen.right() && rect.bottom() <= screen.bottom());
                }
            }
        }
    }

    #[test]
    fn gauge_and_scroll_are_bounded() {
        assert_eq!(progress_bar(150, 3), "[███] 100%");
        assert_eq!(progress_bar(50, 4), "[██░░]  50%");
        assert_eq!(scroll_start(29, 30, 10), 20);
        assert_eq!(scroll_start(99, 0, 10), 0);
        assert_eq!(scroll_start(99, 30, 0), 0);
    }

    #[test]
    fn review_shows_versions_and_selected_state_without_transaction() {
        let mut terminal = Terminal::new(TestBackend::new(100, 12)).unwrap();
        let rows = [
            UpgradeRow {
                name: "dependency",
                current: None,
                target: "2.0",
                download_bytes: Some(1024),
                new_dependency: true,
            },
            UpgradeRow {
                name: "package",
                current: Some("1.0"),
                target: "2.0",
                download_bytes: Some(4096),
                new_dependency: false,
            },
        ];
        terminal
            .draw(|f| {
                draw_upgrade_review(
                    f,
                    "Upgrade",
                    &rows,
                    1,
                    "Total download: 0.00 MiB",
                    "Installed",
                    &["Proceed", "Cancel"],
                    1,
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let line = |y| {
            (0..100)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        };
        assert!(line(2).contains("+ dependency"));
        assert!(line(3).contains("package") && line(3).contains("1.0") && line(3).contains("2.0"));
        assert_eq!(buffer[(1, 3)].bg, NC_CYAN);
        assert!(line(10).contains("Cancel"));
    }

    #[test]
    fn batch_progress_preserves_failure_and_unknown_progress() {
        let mut terminal = Terminal::new(TestBackend::new(80, 12)).unwrap();
        let rows = [
            OperationRow {
                name: "failed-package",
                percent: None,
                status: "Build failed",
                failed: true,
                complete: false,
            },
            OperationRow {
                name: "queued-package",
                percent: None,
                status: "Queued",
                failed: false,
                complete: false,
            },
        ];
        terminal
            .draw(|f| {
                draw_operation_progress(
                    f,
                    "AUR Updates",
                    "1 of 2 processed",
                    Some(50),
                    &rows,
                    Some(1),
                    "Building",
                    "1 failed",
                )
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let line = |y| (0..80).map(|x| buffer[(x, y)].symbol()).collect::<String>();
        assert!(line(3).contains("failed-package") && line(3).contains("Build failed"));
        assert_eq!(buffer[(1, 3)].fg, Color::Red);
        assert!(line(4).contains("Queued") && !line(4).contains('%'));
    }

    #[test]
    fn review_renders_tiny_terminals() {
        for (w, h) in [(1, 1), (10, 3), (22, 6), (40, 8)] {
            let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
            terminal
                .draw(|f| {
                    draw_upgrade_review(
                        f,
                        "Upgrade",
                        &[],
                        0,
                        "0",
                        "Current",
                        &["Proceed", "Cancel"],
                        0,
                    )
                })
                .unwrap();
        }
    }
}
