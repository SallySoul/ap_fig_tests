use svg::node::Node;
use svg::node::element::Group;
use svg::node::element::Path;
use svg::node::element::path::Data;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CellType {
    Blank,
    Outside,
    Inside,
}

#[derive(Clone)]
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<CellType>,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        let cells = vec![CellType::Blank; width * height];
        Grid {
            width,
            height,
            cells,
        }
    }

    pub fn cell(&self, x: usize, y: usize) -> CellType {
        self.cells[y * self.width + x]
    }

    pub fn set_cell(&mut self, x: usize, y: usize, cell: CellType) {
        self.cells[y * self.width + x] = cell;
    }

    pub fn evaluate_domain<F: Fn(usize, usize, usize) -> CellType>(&mut self, t: usize, f: F) {
        for y in 0..self.height {
            for x in 0..self.width {
                let cell = f(x, y, t);
                self.cells[y * self.width + x] = cell;
            }
        }
    }

    pub fn debug_string(&self) -> String {
        let mut buffer = String::new();
        for y in 0..self.height {
            for x in 0..self.width {
                let cell = self.cells[y * self.width + x];
                buffer += match cell {
                    CellType::Blank => "-",
                    CellType::Outside => "O",
                    CellType::Inside => "I",
                }
            }
            buffer += "\n";
        }
        buffer
    }

    pub fn to_svg(&self, cell_size: usize) -> impl Into<Box<dyn Node>> {
        let mut line_group = Group::new();

        for x in 0..self.width + 1 {
            // Create data
            let data = Data::new()
                .move_to((x * cell_size, 0))
                .line_by((0, self.height * cell_size));

            // Create path
            let path = Path::new()
                .set("stroke", "black")
                .set("stroke-width", 0.5)
                .set("stroke", "black")
                .set("stroke-dasharray", "2.5 1")
                .set("d", data);

            // Add to group
            line_group = line_group.add(path);
        }
        for y in 0..self.height + 1 {
            // Create data
            let data = Data::new()
                .move_to((0, y * cell_size))
                .line_by((self.width * cell_size, 0));

            // Create path
            let path = Path::new()
                .set("stroke", "black")
                .set("stroke-width", 0.5)
                .set("stroke", "black")
                .set("stroke-dasharray", "2.5 1")
                .set("d", data);

            // Add to group
            line_group = line_group.add(path);
        }

        for y in 0..self.height {
            for x in 0..self.width {
                let cell = self.cells[y * self.width + x];
                if cell == CellType::Outside {
                    let rect = svg::node::element::Rectangle::new()
                        .set("stroke", "black")
                        .set("fill", "grey")
                        .set("stroke-width", 0.5)
                        .set("x", x * cell_size)
                        .set("y", y * cell_size)
                        .set("width", cell_size)
                        .set("height", cell_size);
                    line_group = line_group.add(rect);
                }
            }
        }

        line_group
    }
}
