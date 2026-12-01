use crate::q_learning_algorithm::{Cache, GRID, QTable, fetch_cache};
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
#[derive(PartialEq)]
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
    let mut max: f64 = f64::NEG_INFINITY;
    let mut action: u8 = 0;
    for (i, val) in q_table.q_values[*state].into_iter().enumerate() {
        //max = row.iter().max_by(|a, b| a.total_cmp(b));
        if val > max {
            max = val;
            action = i as u8;
        }
    }

    if action == 0 {
        return None;
    }

    Some(action)
}

pub fn run() -> std::io::Result<()> {
    let mut terminal = ratatui::init();

    let mut selected_row: usize = 0;
    let mut selected_col: usize = 0;

    let frozen_lake_data: Cache<STATES, ACTIONS> = fetch_cache().expect("Cache miss");
    let mut simulation: Simulation = Simulation::new();

    let tick = Duration::from_millis(300);
    let mut last_tick = Instant::new();

    loop {
        terminal.draw(|frame| render(frame, &selected_row, &selected_col, &frozen_lake_data, &simulation))?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') => break,
                //saturating sub prevents integer underflow
                KeyCode::Up => selected_row = selected_row.saturating_sub(1),
                KeyCode::Down => selected_row = (selected_row + 1).min(GRID - 1),
                KeyCode::Left => selected_col = selected_col.saturating_sub(1),
                KeyCode::Right => selected_col = (selected_col + 1).min(GRID - 1),
                KeyCode::Char(" ") => simulation.status = Status::Idle(false), //play simulation
                KeyCode::Char("R") => simulation.status = Status::Idle(true, //reset simulation
                KeyCode::Char("N") => simulation.status = Status::Stuck, //Pause Simulation
                _ => (),
            };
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
    simulation: &Simulation
) {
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
    );
}

fn render_observation_inner<const STATES: usize, const ACTIONS: usize>(
    frame: &mut Frame,
    area: Rect,
    map: &[[u8; GRID]; GRID],
    q_table: &QTable<STATES, ACTIONS>,
    selected: (&usize, &usize),
) {
    let state = selected.0 * GRID + selected.1;

    let text = match map[*selected.0 as usize][*selected.1 as usize] {
        //use format! if variables in print
        0 => Paragraph::new(vec![
            Line::from("State: Ice"),
            Line::from(""),
            Line::from("Q Values:"),
            Line::from(format!("Left: {}", q_table.q_values[state][0])),
            Line::from(format!("Right: {}", q_table.q_values[state][2])),
            Line::from(format!("Up: {}", q_table.q_values[state][3])),
            Line::from(format!("Down: {}", q_table.q_values[state][1])),
        ])
        .style(Style::new().fg(Color::Black)),
        1 => Paragraph::new(vec![
            Line::from("State: Hole"),
            Line::from(""),
            Line::from("Q Values:"),
            Line::from(format!("Left: {}", q_table.q_values[state][0])),
            Line::from(format!("Right: {}", q_table.q_values[state][2])),
            Line::from(format!("Up: {}", q_table.q_values[state][3])),
            Line::from(format!("Down: {}", q_table.q_values[state][1])),
        ])
        .style(Style::new().fg(Color::Black)),
        2 => Paragraph::new(vec![
            Line::from("State: Goal"),
            Line::from(""),
            Line::from("Q Values:"),
            Line::from(format!("Left: {}", q_table.q_values[state][0])),
            Line::from(format!("Right: {}", q_table.q_values[state][2])),
            Line::from(format!("Up: {}", q_table.q_values[state][3])),
            Line::from(format!("Down: {}", q_table.q_values[state][1])),
        ])
        .style(Style::new().fg(Color::Black)),
        _ => Paragraph::new(Vec::new()),
    };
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
                if simulation.status == Status::Idle(false) && simulation.agent == (*selected.0, *selected.1)){
                    //agent
                }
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
                if simulation.status == Status::Idle(false) && simulation.agent == (*selected.0, *selected.1)){
                    //agent
                }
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
                if simulation.status == Status::Idle(false) && simulation.agent == (*selected.0, *selected.1)){
                    //agent
                }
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
                if simulation.status == Status::Idle(false) && simulation.agent == (*selected.0, *selected.1)){
                    //agent
                }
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
