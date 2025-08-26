use ap_2d_figs::*;

fn main() {
    println!("hello world");

    let width = 20;
    let height = 20;

    let mut grid = Grid::new(width, height);

    let criterion = |x: usize, y: usize, t: usize| {
        let w_f = width as f32;
        let h_f = height as f32;
        let x_f = x as f32;
        let y_f = y as f32;
        let t_f = t as f32;

        let r = (w_f.min(h_f)) / 2.0;

        let cx = x_f - w_f / 2.0;
        let cy = y_f - h_f / 2.0;

        if cx * cx + cy * cy <= r * r {
            CellType::Inside 
        } else {
            CellType::Outside
        }
    };

    grid.evaluate_domain(0, criterion);

    print!("{}", grid.debug_string());
}
