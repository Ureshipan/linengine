mod render;
mod line;
mod camera;
mod objects;
mod math;

use crate::render::Render;
use crate::objects::Scene;
use macroquad::prelude::*;

fn window_config() -> Conf {
    Conf {
        window_title: "LinEngine".to_owned(),
        window_height: 600,
        window_width: 900,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_config)]
async fn main() {
    println!("Hello, world!");
    let mut scene = Scene::new(None, None);
    
    /**/

    /**/

    loop {
        clear_background(BLACK);

        next_frame().await;
    }
}
