use crate::config::Config;
use crate::grid::Grid;
use crate::patterns;
use crate::renderer::Renderer;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::error::Error;
use std::path::Path;

#[derive(PartialEq)]
pub enum AppState {
    Running,
    Paused,
    Editing,
    Quit,
}

pub struct App {
    pub grid: Grid,
    pub renderer: Renderer,
    pub config: Config,
    pub state: AppState,
    pub cursor_pos: (usize, usize),
}

impl App {
    pub fn new(config: Config) -> Result<Self, Box<dyn Error>> {
        let mut grid = Grid::new(config.width, config.height);

        if let Some(ref pattern_path) = config.pattern {
            let pattern = patterns::load_pattern(Path::new(pattern_path))?;
            patterns::place_pattern(&mut grid, &pattern, config.width / 4, config.height / 4);
        } else {
            grid.randomize(config.initial_density);
        }

        let renderer = Renderer::new()?;

        Ok(Self {
            grid,
            renderer,
            config,
            state: AppState::Running,
            cursor_pos: (0, 0),
        })
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Result<(), Box<dyn Error>> {
        match (self.state == AppState::Editing, key.code) {
            (_, KeyCode::Char('q')) | (_, KeyCode::Esc) => self.state = AppState::Quit,
            (_, KeyCode::Char('c')) if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.state = AppState::Quit
            }

            // Shared controls
            (_, KeyCode::Char(' ')) => {
                self.state = match self.state {
                    AppState::Running => AppState::Paused,
                    AppState::Paused => AppState::Running,
                    AppState::Editing => AppState::Paused,
                    AppState::Quit => AppState::Quit,
                }
            }

            // Editing mode specific
            (true, KeyCode::Up) => {
                if self.cursor_pos.1 > 0 {
                    self.cursor_pos.1 -= 1;
                }
            }
            (true, KeyCode::Down) => {
                if self.cursor_pos.1 < self.grid.height() - 1 {
                    self.cursor_pos.1 += 1;
                }
            }
            (true, KeyCode::Left) => {
                if self.cursor_pos.0 > 0 {
                    self.cursor_pos.0 -= 1;
                }
            }
            (true, KeyCode::Right) => {
                if self.cursor_pos.0 < self.grid.width() - 1 {
                    self.cursor_pos.0 += 1;
                }
            }
            (true, KeyCode::Enter) => {
                self.grid.toggle(self.cursor_pos.0, self.cursor_pos.1);
            }

            // General controls
            (false, KeyCode::Char('e')) => {
                self.state = AppState::Editing;
                self.cursor_pos = (self.grid.width() / 2, self.grid.height() / 2);
            }
            (_, KeyCode::Char('r')) => {
                self.grid.clear();
                self.grid.randomize(self.config.initial_density);
            }
            (_, KeyCode::Char('c')) => {
                self.grid.clear();
            }
            (_, KeyCode::Char('+')) | (_, KeyCode::Char('=')) => {
                self.config.fps = (self.config.fps + 1).min(60);
            }
            (_, KeyCode::Char('-')) | (_, KeyCode::Char('_')) => {
                self.config.fps = self.config.fps.saturating_sub(1).max(1);
            }
            (_, KeyCode::Char('n')) if self.state != AppState::Running => {
                self.grid.step(self.config.toroidal);
            }
            (_, KeyCode::Char('s')) => {
                patterns::save_grid(&self.grid, "Manual Save", Path::new("save.json"))?;
            }
            (_, KeyCode::Char('l')) => {
                if let Ok(pattern) = patterns::load_pattern(Path::new("save.json")) {
                    self.grid.clear();
                    patterns::place_pattern(&mut self.grid, &pattern, 0, 0);
                }
            }
            (_, KeyCode::Char(digit)) if digit.is_ascii_digit() && digit != '0' => {
                let pattern_names = [
                    "glider.json",
                    "blinker.json",
                    "block.json",
                    "toad.json",
                    "beacon.json",
                    "pulsar.json",
                    "gosper_glider_gun.json",
                ];
                let idx = (digit.to_digit(10).unwrap() as usize).saturating_sub(1);
                if idx < pattern_names.len() {
                    let path = format!("patterns/{}", pattern_names[idx]);
                    if let Ok(pattern) = patterns::load_pattern(Path::new(&path)) {
                        let width = self.grid.width();
                        let height = self.grid.height();
                        patterns::place_pattern(&mut self.grid, &pattern, width / 4, height / 4);
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    pub fn handle_resize(&mut self, _w: u16, _h: u16) -> Result<(), Box<dyn Error>> {
        self.renderer.clear_screen()?;
        Ok(())
    }
}
