// Encode arbitrary transform.
// SVG transforms are wonky though, beware
// https://developer.mozilla.org/en-US/docs/Web/SVG/Tutorials/SVG_from_scratch/Basic_transformations#complex_transformations_with_matrix
#[derive(Copy, Clone, Debug)]
pub struct TransformMatrix {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub e: f32,
    pub f: f32,
}

impl TransformMatrix {
    pub fn translate(&self, x: f32, y: f32) -> TransformMatrix {
        let mut copy = *self;

        copy.e += x;
        copy.f += y;

        copy
    }

    pub fn property_string(&self) -> String {
        format!(
            "matrix({} {} {} {} {} {})",
            self.a, self.b, self.c, self.d, self.e, self.f
        )
    }

    pub fn apply(&self, x: f32, y: f32) -> (f32, f32) {
        let nx = self.a * x + self.c * y + self.e;
        let ny = self.b * x + self.d * y + self.f;
        (nx, ny)
    }
}
