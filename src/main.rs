mod point; 
mod drawing; 
use macroquad::prelude::*;
use point::*;
use drawing::*;

#[macroquad::main("CHAIKIN")]
async fn main() {
    let mut points:Vec<Point> = vec![]; 
    loop {
        
        clear_background(BLACK);

        let click_mouse = is_mouse_button_pressed(MouseButton::Left);

        if click_mouse {
            let point = mouse_position(); //return tuple (f32, f32)
            add_point(&mut points, point);
        }
        draw_circle_point(&points);
        next_frame().await
    }
}

//Creation Window
//Interaction mouse : Detection clic et récuperer la position  du cursreur 
    //is_mouse_bvutton_pressed(MouseButton::Left) => detect clic left pdt frame courant
    //mouse_position: coordonnées x, y d mous 