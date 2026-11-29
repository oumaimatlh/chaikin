use macroquad::prelude::*;

#[derive(Debug, Clone)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

pub fn add_point(points: &mut Vec<Point>, point: (f32, f32)) {
    let epsilon = 5.0;

    if let Some(last) = points.last() {
        let dx = last.x - point.0;
        let dy = last.y - point.1;
        let distance_sq = dx * dx + dy * dy;

        if distance_sq <= epsilon * epsilon {
            return;
        }
    }

    points.push(Point {
        x: point.0,
        y: point.1,
    });
}

pub fn draw_circle_point(points: &Vec<Point>) {
    for point in points {
        draw_circle_lines(point.x, point.y, 2.0, 1.0, WHITE);
    }
}

pub fn draw_line_points(points: &Vec<Point>) {
    for i in 0..points.len() {
        if i + 1 < points.len() {
            draw_line(
                points[i + 1].x,
                points[i + 1].y,
                points[i].x,
                points[i].y,
                1.0,
                VIOLET,
            );
        }
    }
}
