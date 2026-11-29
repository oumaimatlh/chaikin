use macroquad::prelude::*;

#[derive(Debug, Clone)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

pub fn add_point(points: &mut Vec<Point>, point: (f32, f32)) {
    if let Some(last) = points.last() {
        if last.x == point.0 && last.y == point.1 {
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
