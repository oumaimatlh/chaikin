use super::drawing::Point;

pub fn chaikin_iteration(points: &[Point]) -> Vec<Point> {
    if points.len() < 2 {
        return points.to_vec();
    }

    let mut new_points = Vec::with_capacity(2 * (points.len() - 1));

    for pair in points.windows(2) {
        let p1 = &pair[0];
        let p2 = &pair[1];

        let q = Point {
            x: 0.75 * p1.x + 0.25 * p2.x,
            y: 0.75 * p1.y + 0.25 * p2.y,
        };

        let r = Point {
            x: 0.25 * p1.x + 0.75 * p2.x,
            y: 0.25 * p1.y + 0.75 * p2.y,
        };

        new_points.push(q);
        new_points.push(r);
    }

    new_points[0] = points[0].clone();
    let last_index = new_points.len() - 1;
    new_points[last_index] = points[points.len() - 1].clone();

    new_points
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(x: f32, y: f32) -> Point {
        Point { x, y }
    }

    #[test]
    fn test_coordinates() {
        let out = chaikin_iteration(&[pt(0.0, 0.0), pt(100.0, 0.0), pt(100.0, 100.0)]);
        assert_eq!((out[0].x, out[0].y), (0.0, 0.0));
        assert_eq!((out[1].x, out[1].y), (75.0, 0.0));
        assert_eq!((out[2].x, out[2].y), (100.0, 25.0));
        assert_eq!((out[3].x, out[3].y), (100.0, 100.0));
    }

    #[test]
    fn test_point_count() {
        let out = chaikin_iteration(&[pt(0.0, 0.0), pt(50.0, 50.0), pt(100.0, 0.0)]);
        assert_eq!(out.len(), 2 * 3 - 2);
    }

    #[test]
    fn test_seven_iterations_count() {
        let mut pts = vec![pt(0.0, 0.0), pt(50.0, 50.0), pt(100.0, 0.0)];

        for _ in 0..7 {
            let n = pts.len();
            pts = chaikin_iteration(&pts);
            assert_eq!(pts.len(), 2 * n - 2);
        }

        assert_eq!(pts.len(), 2);
    }

    #[test]
    fn test_edge_cases() {
        assert_eq!(chaikin_iteration(&[]).len(), 0);
        assert_eq!(chaikin_iteration(&[pt(1.0, 1.0)]).len(), 1);
        assert_eq!(chaikin_iteration(&[pt(0.0, 0.0), pt(10.0, 10.0)]).len(), 2);
    }
}
