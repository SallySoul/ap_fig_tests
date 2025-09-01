use ap_2d_figs::*;

fn main() {
    let width = 20;
    let height = 20;
    let steps = 7;

    let mut time_stack = TimeStack::new(width, height, steps);
    let mut opacities = vec![0.1; steps];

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

    let i = 4;
    opacities[i] = 0.8;
    time_stack.grids[i].evaluate_domain(i, criterion); 


    time_stack.create_svg_document(&"time_stack.svg", &opacities);
}
