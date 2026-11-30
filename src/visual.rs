use crate::q_learning_algorithm::{Cache, GRID, fetch_cache};
use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
};
use std::time::{Duration, Instant};

pub fn run() -> std::io::Result<()> {
    let mut terminal = ratatui::init();

    let mut selected_row: usize = 0;
    let mut selected_col: usize = 0;

    loop {
        terminal.draw(|frame| render(frame, &selected_row, &selected_col))?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') => break,
                //saturating sub prevents integer underflow
                KeyCode::Up => selected_row = selected_row.saturating_sub(1),
                KeyCode::Down => selected_row = (selected_row + 1).min(GRID - 1),
                KeyCode::Left => selected_col = selected_col.saturating_sub(1),
                KeyCode::Right => selected_col = (selected_col + 1).min(GRID - 1),
                _ => (),
            };
        }
    }

    ratatui::restore();
    Ok(())
}

fn render(frame: &mut Frame, selected_row: &usize, selected_col: &usize) {
    let top = Rect::new(0, 0, frame.area().width, 1);

    //title
    frame.render_widget(
        Line::from_iter([
            Span::from("Frozen Lake").style(Style::new().fg(Color::Blue).bold()),
            Span::from(" (Press 'q' to quit)"),
        ])
        .centered(),
        top,
    );

    let layout = Layout::default()
        .direction(Direction::Horizontal)
        .margin(2)
        .spacing(2)
        .constraints(vec![Constraint::Percentage(70), Constraint::Percentage(30)])
        .split(frame.area());

    //render_widget(widget, area)
    //map
    frame.render_widget(
        Block::bordered()
            .border_type(BorderType::Rounded)
            .style(Style::new().fg(Color::Black).bold())
            .title("Map"),
        layout[0],
    );

    const n: usize = GRID * GRID;
    let frozen_lake_data: Cache<n, GRID> = fetch_cache().expect("Cache miss");

    //inner grid (the actual map)
    render_grid(
        frame,
        Block::bordered()
            .border_type(BorderType::Rounded)
            .style(Style::new().fg(Color::Black).bold())
            .title("Map")
            .inner(layout[0]),
        GRID as u8,
        &frozen_lake_data.map,
        (selected_row, selected_col),
    );

    //observation
    frame.render_widget(
        Block::bordered()
            .border_type(BorderType::Rounded)
            .style(Style::new().fg(Color::Black).bold())
            .title("Observation"),
        layout[1],
    );
}

fn render_grid(
    frame: &mut Frame,
    area: Rect,
    grid: u8,
    map: &[[u8; GRID]; GRID],
    selected: (&usize, &usize),
) {
    let rows = Layout::vertical(vec![Constraint::Fill(1); grid as usize]).split(area);

    for (i, row_area) in rows.iter().enumerate() {
        let cols = Layout::horizontal(vec![Constraint::Fill(1); grid as usize]).split(*row_area);

        for (j, cell) in cols.iter().enumerate() {
            if i == 0 && j == 0 {
                let border_style = if (i, j) == (*selected.0, *selected.1) {
                    Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                } else {
                    Style::new().fg(Color::Black)
                };
                frame.render_widget(
                    Block::bordered()
                        .border_style(border_style)
                        .style(Style::new().fg(Color::White))
                        .title("Start"),
                    *cell,
                );
                continue;
            }

            if map[i][j] == 0 {
                let border_style = if (i, j) == (*selected.0, *selected.1) {
                    Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                } else {
                    Style::new().fg(Color::Black)
                };

                frame.render_widget(
                    Block::bordered()
                        .border_style(border_style)
                        .style(Style::new().fg(Color::White))
                        .title("Ice"),
                    *cell,
                );
            } else if map[i][j] == 1 {
                let border_style = if (i, j) == (*selected.0, *selected.1) {
                    Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                } else {
                    Style::new().fg(Color::Blue)
                };

                frame.render_widget(
                    Block::bordered()
                        .border_style(border_style)
                        .style(Style::new().fg(Color::White))
                        .title("Hole"),
                    *cell,
                );
            } else {
                let border_style = if (i, j) == (*selected.0, *selected.1) {
                    Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                } else {
                    Style::new().fg(Color::Green)
                };

                frame.render_widget(
                    Block::bordered()
                        .border_style(border_style)
                        .style(Style::new().fg(Color::White))
                        .title("Goal"),
                    *cell,
                );
            }
        }
    }
}
