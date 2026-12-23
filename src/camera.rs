use euclid::default::Point3D;

pub struct Camera {
    pub place: Point3D<u32>,
    pub h_angle: f32,
    pub v_angle: f32,
}

impl Camera {
    pub fn new(place: Option<Point3D<u32>>, h_angle: Option<f32>, v_angle: Option<f32>) -> Self {
        let result_place: Point3D<u32>;
        let result_h_angle: f32;
        let result_v_angle: f32;
        match place {
            None => result_place = Point3D::new(0, 0, 0),
            Some(place) => result_place = place,
        }
        match h_angle {
            None => result_h_angle = 0.0,
            Some(h_angle) => result_h_angle = h_angle,
        }
        match v_angle {
            None => result_v_angle = 0.0,
            Some(v_angle) => result_v_angle = v_angle,
        }
        return Self {place: result_place, h_angle: result_h_angle, v_angle: result_v_angle};
    }

    pub fn move_self(mut self, delta: Point3D<u32>) {
        self.place.x += delta.x;
        self.place.y += delta.y;
        self.place.z += delta.z;
    }

    pub fn rotate_self(mut self, h_delta: f32, v_delta: f32) {
        self.h_angle += h_delta;
        
        if self.h_angle >= 360.0 {
            self.h_angle -= 360.0
        } if self.h_angle < 0.0 {
            self.h_angle += 360.0
        } 

        self.v_angle += v_delta;

        if self.v_angle >= 360.0 {
            self.v_angle -= 360.0
        } if self.v_angle < 0.0 {
            self.v_angle += 360.0
        } 
    }
}