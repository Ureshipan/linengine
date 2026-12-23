use euclid::default::Point3D;
use macroquad::camera;
use crate::line::Line;
use crate::camera::Camera;


pub struct Scene {
    pub camera: Camera,
    lines: Vec<Line>
}

impl Scene {
    pub fn new(camera: Option<Camera>, lines: Option<Vec<Line>>) -> Self {
        let result_camera: Camera;
        match camera {
            None => result_camera = Camera::new(None, None, None),
            Some(camera) => result_camera = camera
        }

        let result_lines ;
        match lines {
            None => result_lines = Vec::new(),
            Some(lines) => result_lines = lines
        }

        return Self {camera: result_camera, lines: result_lines}
    }

    pub fn add_line(&mut self, line: Line) {
        self.lines.push(line);
    }

    pub fn remove_line(&mut self, line: Line) {
        self.lines.retain(|x| !(x.p1 == line.p1 && x.p2 == line.p2));
    }
}