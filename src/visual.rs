use crate::q_learning_algorithm::{Cache, GRID, QTable, fetch_cache, new, EPISODES};
use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, Paragraph},
};
use std::time::{Duration, Instant};

const DIRECTIONS: [(i8, i8); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
const STATES: usize = GRID * GRID;
const ACTIONS: usize = 4;

#[derive(Debug, PartialEq)]
enum Status {
    Idle(bool),
    Stuck,
    Goal,
    //training simulation
    Truncated,
}

struct Simulation {
    agent: (usize, usize),
    //for training simulation
    steps: u32,
    status: Status,
}

impl Simulation {
    fn new() -> Self {
        Self {
            agent: (0, 0),
            steps: 0,
            status: Status::Idle(true),
        }
    }

    fn step<const STATES: usize, const ACTIONS: usize>(
        &mut self,
        map: &[[u8; GRID]; GRID],
        q_table: &QTable<STATES, ACTIONS>,
    ) {
        if self.status == Status::Idle(true) {
            return;
        }

        let state = self.agent.0 * GRID + self.agent.1;

        let Some(action) = greedy::<STATES, ACTIONS>(q_table, &state) else {
            //hole edge case
            self.status = Status::Stuck;
            return;
        };

        let (dir_row, dir_col) = DIRECTIONS[action as usize];

        //short circuit evaluation
        let row = self.agent.0 as i8 + dir_row;
        let col = self.agent.1 as i8 + dir_col;
        if row >= 0 && col >= 0 && (row as usize) < GRID && (col as usize) < GRID {
            self.agent = (row as usize, col as usize);
        }

        self.status = match map[self.agent.0][self.agent.1] {
            //hole
            1 => Status::Stuck,
            2 => Status::Goal,
            _ => Status::Idle(false),
        };
    }
}

//finds best action using q table
fn greedy<const STATES: usize, const ACTIONS: usize>(
    q_table: &QTable<STATES, ACTIONS>,
    state: &usize,
) -> Option<u8> {
    let mut best = None;

    for (i, val) in q_table[*state].iter().enumerate() {
        if best.is_none_or(|action| val > &q_table.q_values[*state][action as usize]) {
            best = Some(i as u8);
        }
    }
    best
}

pub fn run() -> std::io::Result<()> {
    let mut terminal = ratatui::init();

    let mut selected_row: usize = 0;
    let mut selected_col: usize = 0;

    let mut frozen_lake_data: Cache<STATES, ACTIONS> = fetch_cache().expect("Cache miss");
    let mut simulation: Simulation = Simulation::new();

    let tick = Duration::from_millis(300);
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|frame| {
            render(
                frame,
                &selected_row,
                &selected_col,
                &frozen_lake_data,
                &simulation,
            )
        })?;

        if event::poll(tick.saturating_sub(last_tick.elapsed()))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') => break,
                        //saturating sub prevents integer underflow
                        KeyCode::Up => selected_row = selected_row.saturating_sub(1),
                        KeyCode::Down => selected_row = (selected_row + 1).min(GRID - 1),
                        KeyCode::Left => selected_col = selected_col.saturating_sub(1),
                        KeyCode::Right => selected_col = (selected_col + 1).min(GRID - 1),
                        KeyCode::Char(' ') => {
                            if simulation.status == Status::Idle(false) {
                                simulation.status = Status::Idle(true);
                            } else if simulation.status == Status::Idle(true) {
                                simulation.status = Status::Idle(false);
                            }
                        }
                        //play simulation
                        KeyCode::Char('r') => simulation = Simulation::new(), //reset simulation
                        KeyCode::Char('m') => {
                            new();
                            frozen_lake_data = fetch_cache().expect("Cache miss");
                            simulation = Simulation::new();
                        }
                        _ => (),
                    };
                }
            }
        }
        if last_tick.elapsed() >= tick {
            if simulation.steps >= STATES as u32 {
                simulation.status = Status::Truncated;
            }

            if simulation.status == Status::Idle(false) {
                simulation
                    .step::<STATES, ACTIONS>(&frozen_lake_data.map, &frozen_lake_data.q_table);
                selected_row = simulation.agent.0;
                selected_col = simulation.agent.1;
                simulation.steps += 1;
            }
            last_tick = Instant::now();
        }
    }

    ratatui::restore();
    Ok(())
}

fn render<const STATES: usize, const ACTIONS: usize>(
    frame: &mut Frame,
    selected_row: &usize,
    selected_col: &usize,
    frozen_lake_data: &Cache<STATES, ACTIONS>,
    simulation: &Simulation,
) {
    let top = Rect::new(0, 0, frame.area().width, 1);

    //title
    frame.render_widget(
        Line::from_iter([
            Span::from("Frozen Lake").style(Style::new().fg(Color::Blue).bold()),
            Span::from(" (q - Quit • r - Reset • m - New Map • Space - Start/Pause)"),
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

    let map = Block::bordered()
        .border_type(BorderType::Rounded)
        .style(Style::new().fg(Color::Black).bold())
        .title("Map");

    let map_inner = map.inner(layout[0]);

    frame.render_widget(map, layout[0]);

    //inner grid (the actual map)
    render_grid(
        frame,
        map_inner,
        GRID as u8,
        &frozen_lake_data.map,
        (selected_row, selected_col),
        simulation,
    );

    //observation
    let observation = Block::bordered()
        .border_type(BorderType::Rounded)
        .style(Style::new().fg(Color::Black).bold())
        .title("Observation");

    let observation_inner = observation.inner(layout[1]);

    frame.render_widget(observation, layout[1]);

    render_observation_inner::<STATES, ACTIONS>(
        frame,
        observation_inner,
        &frozen_lake_data.map,
        &frozen_lake_data.q_table,
        (selected_row, selected_col),
        simulation,
    );
}

fn render_observation_inner<const STATES: usize, const ACTIONS: usize>(
    frame: &mut Frame,
    area: Rect,
    map: &[[u8; GRID]; GRID],
    q_table: &QTable<STATES, ACTIONS>,
    selected: (&usize, &usize),
    simulation: &Simulation,
) {
    let state = selected.0 * GRID + selected.1;

    let tile: &'static str = match map[*selected.0 as usize][*selected.1 as usize] {
        0 => "Ice",
        1 => "Hole",
        2 => "Goal",
        _ => "",
    };

    let status: &'static str = match simulation.status {
        Status::Idle(false) => "Active",
        Status::Idle(true) => "Idle",
        Status::Stuck => "Stuck",
        Status::Truncated => "Truncated",
        Status::Goal => "Goal",
    };

    let text = Paragraph::new(vec![
        Line::from(format!("State: ({},{})", selected.0, selected.1)),
        Line::from(format!("Tile: {}", tile)),
        Line::from(""),
        Line::from("Q Values:"),
        Line::from(format!("Left: {}", q_table.q_values[state][0])),
        Line::from(format!("Right: {}", q_table.q_values[state][2])),
        Line::from(format!("Up: {}", q_table.q_values[state][3])),
        Line::from(format!("Down: {}", q_table.q_values[state][1])),
        Line::from(""),
        Line::from(""),
        Line::from("-----Agent Status-----"),
        Line::from(format!("Agent Status: {}", status)),
        Line::from(format!("Steps: {}", simulation.steps)),
        Line::from(format!("Episodes: {}", EPISODES)),
    ])
    .style(Style::new().fg(Color::Black));

    frame.render_widget(text, area);
}

fn render_grid(
    frame: &mut Frame,
    area: Rect,
    grid: u8,
    map: &[[u8; GRID]; GRID],
    selected: (&usize, &usize),
    simulation: &Simulation,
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
                let block = Block::bordered()
                    .border_style(border_style)
                    .style(Style::new().fg(Color::White))
                    .title("Start");

                let block_inner = block.inner(*cell);
                frame.render_widget(block, *cell);

                if simulation.agent == (i, j) {
                    let mid = Rect::new(
                        block_inner.x,
                        block_inner.y + block_inner.height / 2,
                        block_inner.width,
                        1,
                    );
                    frame.render_widget(
                        Paragraph::new("◆ Agent")
                            .alignment(Alignment::Center)
                            .style(Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                        mid,
                    );
                }

                continue;
            }

            if map[i][j] == 0 {
                let border_style = if (i, j) == (*selected.0, *selected.1) {
                    Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                } else {
                    Style::new().fg(Color::Black)
                };

                let block = Block::bordered()
                    .border_style(border_style)
                    .style(Style::new().fg(Color::White))
                    .title("Ice");

                let block_inner = block.inner(*cell);
                frame.render_widget(block, *cell);

                if simulation.agent == (i, j) {
                    let mid = Rect::new(
                        block_inner.x,
                        block_inner.y + block_inner.height / 2,
                        block_inner.width,
                        1,
                    );
                    frame.render_widget(
                        Paragraph::new("◆ Agent")
                            .alignment(Alignment::Center)
                            .style(Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                        mid,
                    );
                }
            } else if map[i][j] == 1 {
                let border_style = if (i, j) == (*selected.0, *selected.1) {
                    Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                } else {
                    Style::new().fg(Color::Blue)
                };

                let block = Block::bordered()
                    .border_style(border_style)
                    .style(Style::new().fg(Color::White))
                    .title("Hole");

                let block_inner = block.inner(*cell);
                frame.render_widget(block, *cell);

                if simulation.agent == (i, j) {
                    let mid = Rect::new(
                        block_inner.x,
                        block_inner.y + block_inner.height / 2,
                        block_inner.width,
                        1,
                    );
                    frame.render_widget(
                        Paragraph::new("◆ Agent")
                            .alignment(Alignment::Center)
                            .style(Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                        mid,
                    );
                }
            } else {
                let border_style = if (i, j) == (*selected.0, *selected.1) {
                    Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
                } else {
                    Style::new().fg(Color::Green)
                };

                let block = Block::bordered()
                    .border_style(border_style)
                    .style(Style::new().fg(Color::White))
                    .title("Goal");

                let block_inner = block.inner(*cell);
                frame.render_widget(block, *cell);

                if simulation.agent == (i, j) {
                    let mid = Rect::new(
                        block_inner.x,
                        block_inner.y + block_inner.height / 2,
                        block_inner.width,
                        1,
                    );
                    frame.render_widget(
                        Paragraph::new("◆ Agent")
                            .alignment(Alignment::Center)
                            .style(Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                        mid,
                    );
                }
            }
        }
    }
}
