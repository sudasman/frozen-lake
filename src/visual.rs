use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, BorderType},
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
    let layout = Layout::default()
        .direction(Direction::Horizontal)
        .margin(2)
        .spacing(2)
        .constraints(vec![Constraint::Percentage(70), Constraint::Percentage(30)])
        .split(frame.area());

    //render_widget(widget, area)
    frame.render_widget(
        Block::bordered()
        .border_type(BorderType::Rounded)
            .style(Style::new().fg(Color::Black).bold())
            .title("Map"),
        layout[0],
    );

    frame.render_widget(
        Block::bordered()
        .border_type(BorderType::Rounded)
            .style(Style::new().fg(Color::Black).bold())
            .title("Observation"),
        layout[1],
    );
}
