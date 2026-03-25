mod app;
mod config;
mod grid;
mod patterns;
mod renderer;

use app::{App, AppState};
use clap::Parser;
use config::Config;
use crossterm::event::{self, Event};
use std::error::Error;
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn Error>> {
    let config = Config::parse();
    let mut app = App::new(config)?;

    let mut last_tick = Instant::now();

    loop {
        let frame_duration = Duration::from_millis(1000 / app.config.fps);
        let timeout = frame_duration
            .checked_sub(last_tick.elapsed())
            .unwrap_or(Duration::from_secs(0));

        if event::poll(timeout)? {
            match event::read()? {
                Event::Key(key) => {
                    app.handle_key(key)?;
                }
                Event::Resize(w, h) => {
                    app.handle_resize(w, h)?;
                }
                _ => {}
            }
        }

        if app.state == AppState::Quit {
            break;
        }

        if app.state == AppState::Running && last_tick.elapsed() >= frame_duration {
            app.grid.step(app.config.toroidal);
            last_tick = Instant::now();
        }

        app.renderer.render(
            &app.grid,
            &app.config,
            app.state == AppState::Paused || app.state == AppState::Editing,
            if app.state == AppState::Editing {
                Some(app.cursor_pos)
            } else {
                None
            },
        )?;
    }

    Ok(())
}
