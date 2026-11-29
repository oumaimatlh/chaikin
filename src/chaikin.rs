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
