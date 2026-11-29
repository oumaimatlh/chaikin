mod chaikin;
mod drawing;

use chaikin::*;
use drawing::*;
use macroquad::prelude::*;

#[macroquad::main(conf_window)]
async fn main() {
    let mut points: Vec<Point> = vec![];
    let mut current_points: Vec<Point> = vec![];

    let mut is_animated = false;
    let mut iteration = 0;

    let mut check_2point = false;
    let mut last_iteration_time = get_time();

    loop {
        clear_background(BLACK);

        if is_key_pressed(KeyCode::C) {
            points = vec![];
            current_points = vec![];
            is_animated = false;
            iteration = 0;
            check_2point = false;
        }
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        if is_key_pressed(KeyCode::Enter) && points.len() == 2 && !is_animated {
            check_2point = true;
            current_points = points.clone();
        }

        if is_key_pressed(KeyCode::Enter) && points.len() >= 3 && !is_animated {
            is_animated = true;
            iteration = 0;
            current_points = points.clone();
            last_iteration_time = get_time();
        }

        if is_animated {
            let current_time = get_time();
            if current_time - last_iteration_time >= 0.8 {
                if iteration < 7 {
                    current_points = chaikin_iteration(&current_points);
                    iteration += 1;
                } else {
                    current_points = points.clone();
                    iteration = 0;
                }
                last_iteration_time = current_time;
            }
        }

        if !is_animated && !check_2point {
            if is_mouse_button_pressed(MouseButton::Left) {
                let point = mouse_position();
                add_point(&mut points, point);
            }
        }

        draw_circle_point(&points);
        if is_animated || check_2point {
            draw_line_points(&current_points);
        }
        let point_count = if is_animated || check_2point {
            current_points.len()
        } else {
            points.len()
        };
        draw_text(&format!("Points: {point_count}"), 20.0, 30.0, 24.0, WHITE);
        next_frame().await;
    }
}

fn conf_window() -> Conf {
    Conf {
        window_title: "CHAIKIN".to_string(),
        window_width: 900,
        window_height: 900,
        window_resizable: false,

        ..Default::default()
    }
}
