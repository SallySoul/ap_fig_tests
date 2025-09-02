use crate::oned::fig_solver::*;

use svg::Document;
use svg::node::Node;
use svg::node::element::Group;
use svg::node::element::Path;
use svg::node::element::Rectangle;
use svg::node::element::Text;
use svg::node::element::path::Data;

const CELL_SIZE: usize = 20;

pub fn periodic_solve_color_string(_level: usize) -> String {
    "orange".to_string()
}

pub fn cursor_node(x: f32, y: f32, color: String) -> impl Into<Box<dyn Node>> {
    let mut cursor_group = Group::new();

    let block_width = 1.0;
    let stalk_width = 2.0;
    let stalk_length = 4.0;
    let arrow_height = 4.0;
    let arrow_len = 10;
    let left_side_h = CELL_SIZE as f32 / 2.0 - stalk_width / 2.0;

    // Create Path Data
    let data = Data::new()
        .move_to((x, y))
        .line_by((0, CELL_SIZE))
        .line_by((block_width, 0.0))
        .line_by((0.0, -left_side_h))
        .line_by((stalk_length, 0.0))
        .line_by((0.0, arrow_height))
        .line_by((arrow_len, -arrow_height + stalk_width / 2.0))
        .line_by((-arrow_len, -arrow_height + stalk_width / 2.0))
        .line_by((0.0, arrow_height))
        .line_by((-stalk_length, 0.0))
        .line_by((0.0, -left_side_h - stalk_width - 2.0))
        .close();

    // Create Data
    let path = Path::new()
        .set("stroke", "black")
        .set("stroke-width", 0.5)
        .set("fill", color)
        .set("d", data);

    cursor_group = cursor_group.add(path);
    cursor_group
}

pub fn cell_node(x: f32, y: f32, cell: CellType, border: bool) -> impl Into<Box<dyn Node>> {
    // blank cell is no op
    let mut cell_rect = Rectangle::new()
        .set("x", x)
        .set("y", y)
        .set("width", CELL_SIZE)
        .set("height", CELL_SIZE);

    if border {
        cell_rect = cell_rect.set("stroke_width", 0.5).set("stroke", "black");
    }

    match cell {
        CellType::Blank => {
            cell_rect = cell_rect.set("fill", "white");
        }
        CellType::Outside => {
            cell_rect = cell_rect.set("fill", "grey");
        }
        CellType::IC => {
            cell_rect = cell_rect.set("fill", "green");
        }
        CellType::Dependency => {
            cell_rect = cell_rect.set("fill", "fuchsia");
        }
        CellType::Direct(bt) => match bt {
            BoundaryType::None => {
                cell_rect = cell_rect.set("fill", "red");
            }
            BoundaryType::Boundary => {
                cell_rect = cell_rect.set("fill", "firebrick");
            }
        },
        CellType::PeriodicSolve(level) => {
            cell_rect = cell_rect.set("fill", periodic_solve_color_string(level));
        }
    }

    cell_rect
}

pub fn create_legend_group() -> (impl Into<Box<dyn Node>>, (f32, f32)) {
    // Create Legend
    // Blank
    // Outside
    // IC,
    // Direct
    // Direct / Boundary
    // Periodic Solve (2)
    // Periodic Solve (3)
    // Periodic Solve (4)
    // Red Cursor
    // IC Cursor

    let legend_entries = [
        ("Blank", CellType::Blank),
        ("Outside", CellType::Outside),
        ("Initial Value", CellType::IC),
        ("Dependency", CellType::Dependency),
        ("Direct Solved", CellType::Direct(BoundaryType::None)),
        (
            "Direct Solved (Boundary)",
            CellType::Direct(BoundaryType::Boundary),
        ),
        ("Periodic Solve 1", CellType::PeriodicSolve(1)),
    ];

    // Stuff for cell types
    let mut y = 25.0;
    let y_increment = 25.0;
    let label_y_offset = 15.0;

    let mut legend_group = Group::new();

    let lwidth = 215.0;
    let lheight = 255.0;

    // Create bounding box
    let bounding_rect = Rectangle::new()
        .set("x", -10.0)
        .set("y", 0.0)
        .set("width", lwidth)
        .set("height", lheight)
        .set("fill", "white")
        .set("stroke", "black")
        .set("stroke-width", 0.5);
    legend_group = legend_group.add(bounding_rect);

    let legend_title = Text::new("Legend").set("x", 0).set("y", 15);
    legend_group = legend_group.add(legend_title);

    for (label, cell) in legend_entries {
        legend_group = legend_group.add(cell_node(0.0, y, cell, true));
        let outside_label = Text::new(label).set("x", 25.0).set("y", y + label_y_offset);
        legend_group = legend_group.add(outside_label);
        y += y_increment;
    }

    legend_group = legend_group.add(cursor_node(0.0, y, "orangered".to_string()));
    let outside_label = Text::new("Direct Solve Cursor")
        .set("x", 25.0)
        .set("y", y + label_y_offset);
    legend_group = legend_group.add(outside_label);
    y += y_increment;

    legend_group = legend_group.add(cursor_node(0.0, y, "purple".to_string()));
    let outside_label = Text::new("IC Cursor")
        .set("x", 25.0)
        .set("y", y + label_y_offset);
    legend_group = legend_group.add(outside_label);
    y += y_increment;

    (legend_group, (lwidth, lheight))
}

pub fn grid_cells_node(solver: &FigSolver) -> impl Into<Box<dyn Node>> {
    let mut cells_node = Group::new();

    let width = solver.cells[0].len();
    let height = solver.cells.len();

    for x in 0..width {
        for y in 0..height {
            let cell = solver.cells[(height - 1) - y][x];
            let xf = (x * CELL_SIZE) as f32;
            let yf = (y * CELL_SIZE) as f32;
            let cell_node = cell_node(xf, yf, cell, false);
            cells_node = cells_node.add(cell_node);
        }
    }

    cells_node
}

pub fn grid_cursors(solver: &FigSolver) -> impl Into<Box<dyn Node>> {
    let height = solver.cells.len();
    let mut cursor_x_pos: Vec<f32> = solver.cursors.iter().map(|c| (c.cell * CELL_SIZE) as f32).collect();
    let mut sc = cursor_x_pos[0];
    let mut i = 1.0;
    for x in cursor_x_pos.iter_mut().skip(1) {
        if *x == sc {
            *x += i * 5.0;
            i += 1.0
        } else {
            sc = *x;
            i = 1.0
        }
    }

    let mut cursor_group = Group::new();
    for (cursor, x_pos) in solver.cursors.iter().rev().zip(cursor_x_pos.iter().rev()) {
        let cursor_node = cursor_node(
            *x_pos,
            (((height - 1) - cursor.t) * CELL_SIZE) as f32,
            "orangered".to_string(),
        );
        cursor_group = cursor_group.add(cursor_node);
    }
    cursor_group
}

pub fn grid_lines_node(solver: &FigSolver) -> (impl Into<Box<dyn Node>>, (f32, f32)) {
    let mut line_group = Group::new();
    let width = solver.cells[0].len();
    let height = solver.cells.len();

    for x in 0..width + 1 {
        // Create data
        let data = Data::new()
            .move_to((x * CELL_SIZE, 0.0))
            .line_by((0, height * CELL_SIZE));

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
    for y in 0..height + 1 {
        // Create data
        let data = Data::new()
            .move_to((0.0, y * CELL_SIZE))
            .line_by((width * CELL_SIZE, 0));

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

    let gwidth = (width * CELL_SIZE) as f32;
    let gheight = (height * CELL_SIZE) as f32;

    (line_group, (gwidth, gheight))
}

pub fn fig_solver_to_svg<P: AsRef<std::path::Path>>(output: &P, solver: &FigSolver) {
    let (line_group, (line_w, line_h)) = grid_lines_node(solver);

    let (legend_group, (legend_w, legend_h)) = create_legend_group();
    let t_legend_group = Group::new()
        .add(legend_group)
        .set("transform", format!("translate({}, 0.0)", line_w + 15.0));

    let grid_cells_node = grid_cells_node(solver);

    let cursor_group = grid_cursors(solver);

    let document = Document::new()
        .set(
            "viewBox",
            (-15, -15, line_w + 2.0 * 15.0 + legend_w, line_h + 2.0 * 15.0 ),
        )
        .set("preserveAspectRatio", "xMidYMid meet")
        .add(grid_cells_node)
        .add(line_group)
        .add(cursor_group)
        .add(t_legend_group);

    svg::save(output, &document).unwrap();
}
