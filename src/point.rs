pub struct Point {
    pub x:f32,
    pub y:f32
}

pub fn add_point(points: &mut Vec<Point>, point: (f32, f32)) {
    points.push(Point{
        x: point.0,
        y: point.1
    });
}