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

pub fn create_legend_group() -> impl Into<Box<dyn Node>> {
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

    // Create bounding box
    let bounding_rect = Rectangle::new()
        .set("x", -10.0)
        .set("y", 0.0)
        .set("width", 215.0)
        .set("height", 230.0)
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

    legend_group
}

pub fn fig_solver_to_svg<P: AsRef<std::path::Path>>(output: &P) {
    // Create legend
    let legend_group = create_legend_group();

    // Create grid

    let document = Document::new()
        .set("viewBox", (-10, -10, 250, 400))
        .add(legend_group);

    svg::save(output, &document).unwrap();
}
