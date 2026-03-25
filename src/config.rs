use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(author, version, about, long_about = None)]
pub struct Config {
    /// Width of the grid
    #[arg(short = 'W', long, default_value_t = 80)]
    pub width: usize,

    /// Height of the grid
    #[arg(short = 'H', long, default_value_t = 40)]
    pub height: usize,

    /// Generations per second
    #[arg(short = 'f', long, default_value_t = 10)]
    pub fps: u64,

    /// Initial random density (0.0 to 1.0)
    #[arg(short = 'd', long, default_value_t = 0.3)]
    pub initial_density: f64,

    /// Disable toroidal (wrapping) edges
    #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
    pub toroidal: bool,

    /// Character for living cells
    #[arg(long, default_value = "██")]
    pub cell_char: String,

    /// Load a JSON pattern at startup
    #[arg(short = 'p', long)]
    pub pattern: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            width: 80,
            height: 40,
            fps: 10,
            initial_density: 0.3,
            toroidal: true,
            cell_char: "██".to_string(),
            pattern: None,
        }
    }
}
