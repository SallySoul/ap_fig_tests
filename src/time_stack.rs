use crate::*;
use svg::Document;
use svg::node::element::Group;
use svg::node::element::Path;
use svg::node::element::path::Data;

pub struct TimeStack {
    perspective_transform: TransformMatrix,
    pub grids: Vec<Grid>,
    offset: f32,
    cell_size: usize,
    width: usize,
    height: usize,
    ir_factor: f32,
}

impl TimeStack {
    pub fn new(width: usize, height: usize, t: usize) -> Self {
        let perspective_transform = TransformMatrix {
            a: 1.0,
            b: 0.0,
            c: -0.2887,
            d: 0.5,
            e: 00.0,
            f: 00.0,
        };

        let grids = vec![Grid::new(width, height); t];

        TimeStack {
            perspective_transform,
            grids,
            offset: 10.0,
            cell_size: 10,
            width,
            height,
            ir_factor: 1.13753284,
        }
    }

    pub fn create_svg_document<F: AsRef<std::path::Path>>(&self, output: &F, opacities: &[f32]) {
        // Create time stack group
        let mut time_stack_group = Group::new();

        assert_eq!(self.grids.len(), opacities.len());

        // For each Grid
        let mut t = 0.0;
        for (grid, opacity) in self.grids.iter().zip(opacities.iter()) {
            let skew_transform = self
                .perspective_transform
                .translate(0.0, t * self.cell_size as f32 * self.ir_factor);
            t += 1.0;
            let grid_group = grid.to_svg(self.cell_size);
            let skew_grid_group = Group::new()
                .add(grid_group)
                .set("transform", skew_transform.property_string())
                .set("opacity", *opacity);

            time_stack_group = time_stack_group.add(skew_grid_group);
        }

        let (nx, mut ny) = self
            .perspective_transform
            .apply(0.0, (self.height * self.cell_size) as f32);
        ny += (t - 1.0) * self.ir_factor * self.cell_size as f32;
        println!("nx: {nx}");

        // Create data
        let data = Data::new()
            .move_to((nx, ny))
            .line_by((0, -(self.height as f32) * self.cell_size as f32));

        // Create path
        let time_path = Path::new()
            .set("stroke", "purple")
            .set("stroke-width", 0.5)
            .set("stroke", "black")
            .set("d", data);

        time_stack_group = time_stack_group.add(time_path);

        let min_x = nx - self.offset;
        let min_y = 0.0 - self.offset;
        let max_y = ny + self.offset;
        let max_x = (self.width * self.cell_size) as f32 + self.offset;

        println!("min x: {min_x}, min_y: {min_y}, max_x: {max_x}, max_y: {max_y}");

        let document = Document::new()
            .set(
                "viewBox",
                (
                    min_x,
                    min_y,
                    max_x - min_x,
                    max_y - min_y,
                ),
            )
            .add(time_stack_group);

        svg::save(output, &document).unwrap();
    }
}
