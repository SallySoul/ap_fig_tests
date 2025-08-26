use ap_2d_figs::*;
use svg::Document;
use svg::node::element::Group;
use svg::node::element::Path;
use svg::node::element::path::Data;

fn main() {
    let width = 10;
    let height = 6;
    let mut line_group = Group::new();

    let offset = 2;
    let cell_unit = 10;

    for x in 0..width + 1 {
        // Create data
        let data = Data::new()
            .move_to((x * cell_unit + offset, offset))
            .line_by((0, height * cell_unit));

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
            .move_to((offset, y * cell_unit + offset))
            .line_by((width * cell_unit, 0));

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

    let rect = svg::node::element::Rectangle::new()
        .set("stroke", "red")
        .set("fill", "blue")
        .set("stroke-width", 0.5)
        .set("x", offset)
        .set("y", offset)
        .set("width", cell_unit)
        .set("height", cell_unit);

    line_group = line_group.add(rect);

    line_group = line_group.set("transform", "matrix(1.0 0.0 -0.2887 0.5 20.0 20.0)")
        .set("opacity", "0.5");

    let perspective_transform = TransformMatrix {
        a: 1.0,
        b: 0.0,
        c: -0.2887,
        d: 0.5,
        e: 20.0,
        f: 20.0,
    };

    let nc = perspective_transform.apply((offset) as f32, (height * cell_unit + offset) as f32);

    // Create data
    let data = Data::new().move_to(nc).line_by((0, -height * cell_unit));

    // Create path
    let time_path = Path::new()
        .set("stroke", "purple")
        .set("stroke-width", 0.5)
        .set("stroke", "black")
        .set("d", data);

    let time_line_group = Group::new().add(time_path);

    let document = Document::new()
        .set(
            "viewBox",
            (
                0,
                0,
                2 * offset + 2 * width * cell_unit,
                2 * offset + 2 * height * cell_unit,
            ),
        )
        .add(line_group)
        .add(time_line_group);

    svg::save("image.svg", &document).unwrap();
}
