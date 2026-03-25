use crate::config::Config;
use crate::grid::Grid;
use crossterm::{
    cursor, execute, queue,
    style::{self, Color, Print, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};
use std::io::{self, Write};

pub struct Renderer {
    stdout: io::Stdout,
    prev_grid: Option<Vec<bool>>,
}

impl Renderer {
    pub fn new() -> io::Result<Self> {
        let mut stdout = io::stdout();
        terminal::enable_raw_mode()?;
        execute!(stdout, terminal::EnterAlternateScreen, cursor::Hide)?;
        Ok(Self {
            stdout,
            prev_grid: None,
        })
    }

    pub fn render(
        &mut self,
        grid: &Grid,
        config: &Config,
        paused: bool,
        cursor_pos: Option<(usize, usize)>,
    ) -> io::Result<()> {
        let (width, height) = (grid.width(), grid.height());
        let current_cells: Vec<bool> = (0..height)
            .flat_map(|y| (0..width).map(move |x| grid.get(x, y)))
            .collect();

        for y in 0..height {
            for x in 0..width {
                let idx = y * width + x;
                let is_alive = current_cells[idx];
                let changed = self
                    .prev_grid
                    .as_ref()
                    .is_none_or(|prev| prev[idx] != is_alive);

                // Always redraw if it's the cursor position
                let is_cursor = cursor_pos.is_some_and(|(cx, cy)| cx == x && cy == y);

                if changed || is_cursor {
                    queue!(self.stdout, cursor::MoveTo(x as u16 * 2, y as u16))?;

                    if is_cursor {
                        queue!(
                            self.stdout,
                            SetForegroundColor(Color::Yellow),
                            Print("><"),
                            style::ResetColor
                        )?;
                    } else if is_alive {
                        queue!(
                            self.stdout,
                            SetForegroundColor(Color::Green),
                            Print(&config.cell_char),
                            style::ResetColor
                        )?;
                    } else {
                        queue!(self.stdout, Print("  "))?;
                    }
                }
            }
        }

        // Render status line
        let status = format!(
            " Gen: {} | Alive: {} | Speed: {} gen/s | {} ",
            grid.generation(),
            grid.count_alive(),
            config.fps,
            if paused { "PAUSED" } else { "RUNNING" }
        );

        queue!(
            self.stdout,
            cursor::MoveTo(0, height as u16),
            Clear(ClearType::CurrentLine),
            SetForegroundColor(Color::Cyan),
            Print(status),
            style::ResetColor
        )?;

        self.stdout.flush()?;
        self.prev_grid = Some(current_cells);
        Ok(())
    }

    pub fn clear_screen(&mut self) -> io::Result<()> {
        execute!(self.stdout, Clear(ClearType::All))?;
        self.prev_grid = None;
        Ok(())
    }

    pub fn restore_terminal(&mut self) -> io::Result<()> {
        terminal::disable_raw_mode()?;
        execute!(self.stdout, terminal::LeaveAlternateScreen, cursor::Show)?;
        Ok(())
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        let _ = self.restore_terminal();
    }
}
