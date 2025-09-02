use crate::fig_solver_to_svg;

#[derive(Copy, Clone, PartialEq, Eq, Hash, Debug)]
pub enum CellType {
    Blank,
    Outside,
    IC,
    Dependency,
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

    pub frame: usize,
}

impl FigSolver {
    pub fn new(width: usize, steps: usize) -> Self {
        let mut cells = vec![vec![CellType::Blank; width]; steps];
        let cursors = vec![Cursor::init(); 2];
        cells[0][0] = CellType::Outside;
        for i in 1..width {
            cells[0][i] = CellType::IC;
        }
        FigSolver { cells, cursors, frame: 0 }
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

    pub fn dependency_chain(&mut self, cells: &[(usize, usize)]) {
        // Rec down, find and mark dependencies.
        // Find three preceding cells
        let mut dependencies = Vec::new();
        for cell_info in cells {
            let cell = cell_info.0;
            let time = cell_info.1;
            
            if self.cells[time - 1][cell - 1] == CellType::Blank {
                self.cells[time - 1][cell - 1] = CellType::Dependency;
                dependencies.push((cell - 1, time - 1));
            }
            if self.cells[time - 1][cell] == CellType::Blank {
                self.cells[time - 1][cell] = CellType::Dependency;
                dependencies.push((cell, time - 1));
            }
            if self.cells[time - 1][cell + 1] == CellType::Blank {
                self.cells[time - 1][cell + 1] = CellType::Dependency;
                dependencies.push((cell + 1, time - 1));
            }
        }

        self.trigger();

        if !dependencies.is_empty() {
            self.dependency_chain(&dependencies);
        }

        for cell_info in dependencies {
            let cell = cell_info.0;
            let time = cell_info.1;
            self.cells[time][cell] = CellType::Direct(BoundaryType::None);
        }
        self.trigger();
    }

    pub fn find_boundary(&mut self) {
        // Solve next red
        let next_cell = self.cursors[0].cell;
        let next_time = self.cursors[0].t;
        // TODO (find dependencies)
        self.cells[next_time][next_cell] = CellType::Dependency;
        self.trigger();

        self.dependency_chain(&[(next_cell, next_time)]);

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
        self.frame += 1;
        let frame_name = format!("frame_{:04}.svg", self.frame);
        println!("Saving frame {}", self.frame);
        fig_solver_to_svg(&frame_name, self);
    }

    pub fn update_cursors(&mut self) {
        // TODO: Something fancy with powers of two,
        // for now
        // lets assume red and IC, so only two
        self.cursors[0].t += 1;
        self.cursors[1].t += 1;
        self.cursors[1].cell += 1;
        self.trigger();
    }
}
