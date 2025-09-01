pub use ap_2d_figs::*;

fn main() {
    let mut fig_solver = FigSolver::new(25, 25);
    fig_solver_to_svg(&"frame_01.svg", &fig_solver);

    fig_solver.find_boundary();
    fig_solver.update_cursors();
    fig_solver_to_svg(&"frame_02.svg", &fig_solver);

    fig_solver.find_boundary();
    fig_solver.update_cursors();
    fig_solver_to_svg(&"frame_03.svg", &fig_solver);
}
