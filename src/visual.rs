use crate::q_learning_algorithm;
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

    loop {
        terminal.draw(render)?;

        if let Event::Key(key) = event::read()? {
            if key.code == KeyCode::Char('q') {
                break;
            }
        }
    }

    ratatui::restore();
    Ok(())
}

fn render(frame: &mut Frame) {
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

    //inner grid (the actual map)
    render_grid(
        frame,
        Block::bordered()
            .border_type(BorderType::Rounded)
            .style(Style::new().fg(Color::Black).bold())
            .title("Map")
            .inner(layout[0]),
        q_learning_algorithm::GRID as u8,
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

fn render_grid(frame: &mut Frame, area: Rect, grid: u8) {
    let rows = Layout::vertical(vec![Constraint::Fill(1); grid as usize]).split(area);

    for (row, row_area) in rows.iter().enumerate() {
        let cols = Layout::horizontal(vec![Constraint::Fill(1); grid as usize]).split(*row_area);

        for (i, cell) in cols.iter().enumerate() {
            frame.render_widget(
                Block::bordered()
                    .border_style(Style::new().fg(Color::Black))
                    .style(Style::new().fg(Color::White))
                    .title("placeholder"),
                *cell,
            );
        }
    }
}
