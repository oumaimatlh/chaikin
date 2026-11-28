use macroquad::prelude::*;
use crate::point::*;

pub fn draw_circle_point(points: &Vec<Point>) {
    for point in points {
        draw_circle(point.x, point.y, 3.0, WHITE);
    }    
}