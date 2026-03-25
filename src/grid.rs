use rand::Rng;

pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<bool>,
    generation: u64,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![false; width * height],
            generation: 0,
        }
    }

    pub fn randomize(&mut self, density: f64) {
        let mut rng = rand::thread_rng();
        for cell in self.cells.iter_mut() {
            *cell = rng.gen_bool(density.clamp(0.0, 1.0));
        }
    }

    pub fn step(&mut self, toroidal: bool) {
        let mut new_cells = vec![false; self.width * self.height];

        for y in 0..self.height {
            for x in 0..self.width {
                let neighbors = self.count_neighbors(x, y, toroidal);
                let alive = self.get(x, y);

                let next_state = matches!((alive, neighbors), (true, 2) | (true, 3) | (false, 3));

                new_cells[y * self.width + x] = next_state;
            }
        }

        self.cells = new_cells;
        self.generation += 1;
    }

    pub fn get(&self, x: usize, y: usize) -> bool {
        if x < self.width && y < self.height {
            self.cells[y * self.width + x]
        } else {
            false
        }
    }

    pub fn set(&mut self, x: usize, y: usize, alive: bool) {
        if x < self.width && y < self.height {
            self.cells[y * self.width + x] = alive;
        }
    }

    pub fn toggle(&mut self, x: usize, y: usize) {
        if x < self.width && y < self.height {
            let index = y * self.width + x;
            self.cells[index] = !self.cells[index];
        }
    }

    pub fn clear(&mut self) {
        self.cells.fill(false);
        self.generation = 0;
    }

    pub fn count_alive(&self) -> usize {
        self.cells.iter().filter(|&&alive| alive).count()
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    fn count_neighbors(&self, x: usize, y: usize, toroidal: bool) -> u8 {
        let mut count = 0;

        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }

                let nx = x as isize + dx;
                let ny = y as isize + dy;

                let (target_x, target_y) = if toroidal {
                    (
                        ((nx + self.width as isize) % self.width as isize) as usize,
                        ((ny + self.height as isize) % self.height as isize) as usize,
                    )
                } else {
                    if nx < 0 || nx >= self.width as isize || ny < 0 || ny >= self.height as isize {
                        continue;
                    }
                    (nx as usize, ny as usize)
                };

                if self.get(target_x, target_y) {
                    count += 1;
                }
            }
        }

        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blinker_oscillates() {
        let mut grid = Grid::new(5, 5);
        grid.set(2, 1, true);
        grid.set(2, 2, true);
        grid.set(2, 3, true);

        grid.step(true);
        assert!(grid.get(1, 2));
        assert!(grid.get(2, 2));
        assert!(grid.get(3, 2));
        assert!(!grid.get(2, 1));
        assert!(!grid.get(2, 3));

        grid.step(true);
        assert!(!grid.get(1, 2));
        assert!(grid.get(2, 2));
        assert!(!grid.get(3, 2));
        assert!(grid.get(2, 1));
        assert!(grid.get(2, 3));
    }

    #[test]
    fn test_block_stable() {
        let mut grid = Grid::new(5, 5);
        grid.set(1, 1, true);
        grid.set(1, 2, true);
        grid.set(2, 1, true);
        grid.set(2, 2, true);

        grid.step(true);
        assert!(grid.get(1, 1));
        assert!(grid.get(1, 2));
        assert!(grid.get(2, 1));
        assert!(grid.get(2, 2));
    }

    #[test]
    fn test_glider_moves() {
        let mut grid = Grid::new(10, 10);
        grid.set(1, 0, true);
        grid.set(2, 1, true);
        grid.set(0, 2, true);
        grid.set(1, 2, true);
        grid.set(2, 2, true);

        for _ in 0..4 {
            grid.step(true);
        }

        assert!(grid.get(2, 1));
        assert!(grid.get(3, 2));
        assert!(grid.get(1, 3));
        assert!(grid.get(2, 3));
        assert!(grid.get(3, 3));
    }

    #[test]
    fn test_empty_grid_stays_empty() {
        let mut grid = Grid::new(5, 5);
        grid.step(true);
        assert_eq!(grid.count_alive(), 0);
    }

    #[test]
    fn test_count_neighbors_center() {
        let mut grid = Grid::new(5, 5);
        grid.set(1, 1, true);
        grid.set(2, 1, true);
        grid.set(3, 1, true);
        assert_eq!(grid.count_neighbors(2, 2, true), 3);
    }

    #[test]
    fn test_count_neighbors_corner() {
        let mut grid = Grid::new(5, 5);
        grid.set(0, 0, true);
        grid.set(4, 4, true);
        assert_eq!(grid.count_neighbors(0, 0, true), 1);
        assert_eq!(grid.count_neighbors(4, 4, true), 1);
    }

    #[test]
    fn test_dead_cell_with_3_neighbors_becomes_alive() {
        let mut grid = Grid::new(5, 5);
        grid.set(1, 1, true);
        grid.set(1, 2, true);
        grid.set(2, 1, true);
        grid.step(true);
        assert!(grid.get(2, 2));
    }

    #[test]
    fn test_alive_cell_with_2_neighbors_survives() {
        let mut grid = Grid::new(5, 5);
        grid.set(1, 1, true);
        grid.set(1, 2, true);
        grid.set(2, 1, true);
        grid.step(true);
        assert!(grid.get(1, 1));
    }

    #[test]
    fn test_alive_cell_with_4_neighbors_dies() {
        let mut grid = Grid::new(5, 5);
        grid.set(1, 1, true);
        grid.set(1, 2, true);
        grid.set(2, 1, true);
        grid.set(2, 2, true);
        grid.set(0, 0, true);
        grid.step(true);
        assert!(!grid.get(1, 1));
    }
}
