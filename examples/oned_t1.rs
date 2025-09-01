pub use ap_2d_figs::*;

fn main() {
    let mut fig_solver = FigSolver::new(10, 5);
    fig_solver_to_svg(&"fig_solver_test.svg");
}
