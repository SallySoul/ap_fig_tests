pub use ap_2d_figs::*;

fn main() {
    let mut fig_solver = FigSolver::new(25, 25);
    fig_solver.find_boundary();
    fig_solver.update_cursors();
    fig_solver.find_boundary();
    fig_solver.update_cursors();
    fig_solver_to_svg(&"fig_solver_test.svg", &fig_solver);
}
