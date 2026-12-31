use iced::{
    Point, Rectangle, Size,
    widget::canvas::{
        Path,
        path::lyon_path::{PathEvent, geom::LineSegment, math, traits::PathIterator},
    },
};

/// Reach beyond visible geometry, in viewport pixels
pub const TOLERANCE: f32 = 6.0;

/// Maximum distance between a curve and its flattened segments, in viewport pixels
const FLATTENING: f32 = 0.25;

/// Whether `point` is within reach of a path stroked `width` canvas units wide
pub fn stroke(path: &Path, point: Point, width: f32) -> bool {
    let point = math::point(point.x, point.y);
    let reach = width.mul_add(0.5, TOLERANCE);

    segments(path).any(|segment| segment.distance_to_point(point) <= reach)
}

/// Whether `point` is inside a filled rectangle or within reach of its edge
pub fn fill(bounds: Rectangle, point: Point) -> bool {
    bounds.distance(point) <= TOLERANCE
}

/// Returns the smallest rectangle containing the flattened path
pub fn extent(path: &Path) -> Option<Rectangle> {
    segments(path)
        .flat_map(|LineSegment { from, to }| [from, to])
        .map(|point| Rectangle::new(Point::new(point.x, point.y), Size::ZERO))
        .reduce(|first, second| first.union(&second))
}

/// Flattens `path` into line segments
fn segments(path: &Path) -> impl Iterator<Item = LineSegment<f32>> + '_ {
    path.raw()
        .iter()
        .flattened(FLATTENING)
        .filter_map(|event| match event {
            PathEvent::Line { from, to } => Some(LineSegment { from, to }),
            PathEvent::End { last, first, close } if close => Some(LineSegment {
                from: last,
                to: first,
            }),
            _ => None,
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use claims::assert_some_eq;
    use rstest::rstest;

    #[rstest]
    #[case::closed(Path::rectangle(Point::new(10.0, 20.0), Size::new(30.0, 40.0)))]
    #[case::open(Path::new(|builder| {
        builder.move_to(Point::new(10.0, 60.0));
        builder.line_to(Point::new(10.0, 20.0));
        builder.line_to(Point::new(40.0, 20.0));
        builder.line_to(Point::new(40.0, 60.0));
    }))]
    fn extent_covers_axis_aligned_edges(#[case] path: Path) {
        assert_some_eq!(
            extent(&path),
            Rectangle::new(Point::new(10.0, 20.0), Size::new(30.0, 40.0))
        );
    }
}
