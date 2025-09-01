#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum CellType {
    Blank,
    Outside,
    IC,
    Direct(BoundaryType),
    PeriodicSolve(usize),
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum BoundaryType {
    None,
    Boundary,
}

// Should be level sets
#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Cursor {
    pub t: usize,
    pub cell: usize,
}

impl Cursor {
    pub fn init() -> Self {
        Cursor { t: 1, cell: 1 }
    }
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum BoundaryOracleResult {
    Inside,
    Outside,
    Boundary,
}

pub struct FigSolver {
    pub cells: Vec<Vec<CellType>>,

    // Up to logT, last one is always general cursor from IC
    pub cursors: Vec<Cursor>,
}

impl FigSolver {
    pub fn new(width: usize, steps: usize) -> Self {
        let mut cells = vec![vec![CellType::Blank; width]; steps];
        let cursors = vec![Cursor::init(); 2];
        cells[0][0] = CellType::Outside;
        for i in 1..width {
            cells[0][i] = CellType::IC;
        }
        FigSolver { cells, cursors }
    }

    pub fn boundary_oracle(&self, cell: usize, _t: usize) -> BoundaryOracleResult {
        match cell {
            0 => BoundaryOracleResult::Outside,
            1 => BoundaryOracleResult::Boundary,
            cell if cell > 1 => BoundaryOracleResult::Boundary,
            _ => {
                unreachable!("WUT");
            }
        }
    }

    pub fn find_boundary(&mut self) {
        // Solve next red
        let next_cell = self.cursors[0].cell;
        let next_time = self.cursors[0].t;
        let r = self.boundary_oracle(next_cell, next_time);
        match r {
            BoundaryOracleResult::Inside => {
                self.cells[next_time][next_cell] = CellType::Direct(BoundaryType::None);
                self.cursors[0].cell -= 1;
                self.trigger();
                self.find_boundary();
            }
            BoundaryOracleResult::Outside => {
                self.cells[next_time][next_cell] = CellType::Outside;
                self.cursors[0].cell += 1;
                self.trigger();
                self.find_boundary();
            }
            BoundaryOracleResult::Boundary => {
                // We're done!
                self.cells[next_time][next_cell] = CellType::Direct(BoundaryType::Boundary);
                self.cells[next_time][next_cell - 1] = CellType::Outside;
                self.trigger();
            }
        }
    }

    pub fn trigger(&mut self) {
        // TODO, write frame
    }

    pub fn update_cursors(&mut self) {
        // TODO: Something fancy with powers of two,
        // for now
        // lets assume red and IC, so only two
        self.cursors[0].t += 1;
        self.cursors[1].t += 1;
        self.cursors[1].cell += 1;
    }
}
