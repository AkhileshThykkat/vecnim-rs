#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// A closed outline made of cubic Bézier curves.
pub struct Path {
    pub start: Point,
    /// Each curve is [handle 1, handle 2, end]. It begins where the previous one ended.
    pub curves: Vec<[Point; 3]>,
}

impl Path {
    /// A circle centred on (0, 0), built from four quarter-circle curves.
    pub fn circle(r: f64) -> Path {
        // Handle length that makes a cubic Bézier pass through the middle of a quarter circle.
        let h = r * 4.0 / 3.0 * (2f64.sqrt() - 1.0);
        let p = |x, y| Point { x, y };
        Path {
            start: p(r, 0.0),
            curves: vec![
                [p(r, h), p(h, r), p(0.0, r)],
                [p(-h, r), p(-r, h), p(-r, 0.0)],
                [p(-r, -h), p(-h, -r), p(0.0, -r)],
                [p(h, -r), p(r, -h), p(r, 0.0)],
            ],
        }
    }

    /// SVG path data: M = move to, C = cubic curve to, Z = close.
    pub fn to_svg(&self) -> String {
        let mut d = format!("M {} {}", self.start.x, self.start.y);
        for [a, b, c] in &self.curves {
            d += &format!(" C {} {}, {} {}, {} {}", a.x, a.y, b.x, b.y, c.x, c.y);
        }
        d + " Z"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn circle_is_round() {
        let path = Path::circle(100.0);
        let mut from = path.start;
        for [a, b, to] in path.curves {
            for i in 0..=20 {
                let t = i as f64 / 20.0;
                let u = 1.0 - t;
                let mix = |p0, p1, p2, p3| {
                    u * u * u * p0 + 3.0 * u * u * t * p1 + 3.0 * u * t * t * p2 + t * t * t * p3
                };
                let distance = mix(from.x, a.x, b.x, to.x).hypot(mix(from.y, a.y, b.y, to.y));
                assert!((distance - 100.0).abs() < 0.03, "distance {distance}");
            }
            from = to;
        }
    }
}
