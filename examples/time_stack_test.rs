use ap_2d_figs::*;

fn main() {
    let time_stack = TimeStack::new(20, 13, 7);

    time_stack.create_svg_document(&"time_stack.svg");
}
