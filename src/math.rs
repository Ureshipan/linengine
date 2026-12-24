use euclid::default::Point3D;
use euclid::default::Point2D;
use euclid::default::Rotation3D;
use euclid::default::Vector3D;
use crate::camera::Camera;

pub fn point_to_screen(point: Point3D<f32>, camera: Camera, sootn: f32) -> Point2D<f32> {
    let rotated_point: Point3D<f32>;
    
    let vert_vector: Vector3D<f32> = Vector3D::new(1.0, 0.0, 0.0);
    let hor_vector: Vector3D<f32> = Vector3D::new(0.0, 1.0, 0.0);

    let vert_rotation = Rotation3D::around_axis(vert_vector.normalize(), euclid::Angle::degrees(camera.h_angle));
    let vert_relative = point - camera.place;

    rotated_point = camera.place + vert_rotation.transform_vector3d(vert_relative);

    let hor_rotation = Rotation3D::around_axis(hor_vector.normalize(), euclid::Angle::degrees(camera.v_angle));
    let hor_relative = rotated_point - camera.place;



}