use crate::grid::Grid;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Debug)]
pub struct Pattern {
    pub name: String,
    pub description: Option<String>,
    pub cells: Vec<(usize, usize)>,
}

pub fn load_pattern(path: &Path) -> Result<Pattern, Box<dyn Error>> {
    let data = fs::read_to_string(path)?;
    let pattern: Pattern = serde_json::from_str(&data)?;
    Ok(pattern)
}

pub fn save_grid(grid: &Grid, name: &str, path: &Path) -> Result<(), Box<dyn Error>> {
    let mut cells = Vec::new();
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            if grid.get(x, y) {
                cells.push((x, y));
            }
        }
    }

    let pattern = Pattern {
        name: name.to_string(),
        description: None,
        cells,
    };

    let data = serde_json::to_string_pretty(&pattern)?;
    fs::write(path, data)?;
    Ok(())
}

pub fn place_pattern(grid: &mut Grid, pattern: &Pattern, offset_x: usize, offset_y: usize) {
    for &(x, y) in &pattern.cells {
        grid.set(x + offset_x, y + offset_y, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use std::io::Write;
    use tempfile::tempdir;

    #[test]
    fn test_load_and_place_pattern() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test_pattern.json");
        let mut file = File::create(&file_path).unwrap();
        writeln!(
            file,
            r#"{{
                "name": "Test",
                "cells": [[0, 0], [1, 1]]
            }}"#
        )
        .unwrap();

        let pattern = load_pattern(&file_path).unwrap();
        let mut grid = Grid::new(5, 5);
        place_pattern(&mut grid, &pattern, 1, 1);

        assert!(grid.get(1, 1));
        assert!(grid.get(2, 2));
        assert!(!grid.get(0, 0));
    }

    #[test]
    fn test_save_and_reload_grid() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("save.json");

        let mut grid = Grid::new(5, 5);
        grid.set(1, 1, true);
        grid.set(2, 2, true);

        save_grid(&grid, "Saved State", &file_path).unwrap();
        let pattern = load_pattern(&file_path).unwrap();

        let mut new_grid = Grid::new(5, 5);
        place_pattern(&mut new_grid, &pattern, 0, 0);

        assert!(new_grid.get(1, 1));
        assert!(new_grid.get(2, 2));
        assert_eq!(new_grid.count_alive(), 2);
    }
}
