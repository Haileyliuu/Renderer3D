pub mod sphere;
pub mod plane;
pub mod polymesh;

use glam::{Mat4, Vec2, Vec3};
use crate::{material::Material, ray::Ray};

pub trait Shape {
    // methods automatically public bc trait is pub

    fn scale(&mut self, amount: f32) {
        self.transform(Mat4::from_scale(Vec3::splat(amount)));
    }

    fn translate(&mut self, offset: Vec3) {
        self.transform(Mat4::from_translation(offset));
    }

    fn rotate_y(&mut self, angle_degrees: f32) {
        let angle = angle_degrees.to_radians();

        self.transform(Mat4::from_rotation_y(angle));
    }
    
    // to store its translate, rotation, scale
    fn transform(&mut self, m: Mat4);

    fn get_material(&self) -> &Material;
    fn set_material(&mut self, material: Material);

    // returns nearest hit between tmin, tmax
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Hit>; 

}

pub struct Hit {
    pub t: f32,     // ray parameter at the hit
    pub p: Vec3,    // hit point = e + t * d
    pub n: Vec3,     // unit surface normal at p
    pub uv: Option<Vec2>, // u, v coordinates on texture, if there is one
}

impl Hit {
    pub fn new(t: f32, p: Vec3, n: Vec3, uv: Option<Vec2>) -> Hit{
        Hit{t, p, n, uv}
    }

    pub fn get_t(&self) -> f32 {
        return self.t;
    }

    pub fn get_n(&self) -> Vec3 {
        return self.n;
    }
}