use glam::Vec3;
use crate::{ray::Ray, shape::{Hit, Shape}, texture::Texture};

#[derive(Clone)]
pub struct Material {
    pub k_d: Vec3,      // diffuse color
    pub k_s: Vec3,      // specular color
    pub p: f32,         // Phong exponent 
    pub k_m: Vec3,      // mirror coefficient (0 = not a mirror)
    pub k_t: Vec3,      // transparency (0 = opaque)
    pub ior: f32,       // index of refraction (1.0 = air)
    pub absorption: Vec3, // how much the light is absorbed while traveling through material
    pub scattering: f32, // light changed direction when hitting particles, both in-scattering (increase radiance) and out-scattering (decrease radiance)
    pub texture: Option<Texture>
}

impl Material {
    pub fn new(k_d: Vec3, k_s: Vec3, p: f32, k_m: Vec3, k_t: Vec3, ior: f32, absorption: Vec3, scattering: f32, texture: Option<Texture>) -> Material{
        
        Material { k_d, k_s, p, k_m, k_t, ior, absorption, scattering, texture}
    }

    // uses Blinn Phong shading to shade pixel 
    pub fn shade_pixel(&self, view_direction: Vec3, hit: &Hit, shapes: &[Box<dyn Shape>], lights: &[Light]) -> Vec3 {
        // Blinn Phong: L = ka Ia + sum(kd I max(0, n · l) + ks I max(0, n · h)^p)
        // Get p, n, and the material: ka, kd, ks, p
        
        // normalize n
        let n = hit.n.normalize();
        
        // compute v, the unit vector toward where ray came from (before: from hitpoint to eye of camera)
        let v = view_direction.normalize();

        // first term ambient: ka Ia 
        // ka = kd; Ia = a small constant, light from everywhere
        let ia = Vec3::new(0.3, 0.3, 0.3);
        let base_color = match (&self.texture, hit.uv) {
            (Some(texture), Some(uv)) => {texture.sample_bilinear(uv)}
            _ => {self.k_d}
        };
        let ambient = base_color * ia;

        // for each light in the scene
        // sum(kd I max(0, n · l) + ks I max(0, n · h)^p)
        let mut L : Vec3 = ambient;
        for light in lights {
            // l points from hit point to light (stores the direction)
            let l = (light.position - hit.p).normalize();
            // t light = distance to light (for shadow)
            let t_light = (light.position - hit.p).length();
            
            // Shadow Test ----------------------
            // Build a ray from p toward the light
            let mut skip_light = false;
            let shadow_ray = Ray::new(hit.p, l);
            let epsilon = 0.0001;
            for shape in shapes {
                if shape.hit(&shadow_ray, epsilon, t_light).is_some() {
                    skip_light = true;
                }
            }
            if !skip_light {
                let diffuse = base_color * light.intensity * n.dot(l).max(0.0);

                // find h: the half vector between l and v
                let h = (v + l).normalize();
                let specular = self.k_s * light.intensity * n.dot(h).max(0.0).powf(self.p);

                L += diffuse + specular;
            }
        }
        
        // clamp L between [0, 1], move clamp to after calculate reflection, in render.rs
        //L = L.clamp(Vec3::ZERO, Vec3::ONE);

        // return the color of the pixel
        return L;

    }
}

pub struct Light {
    pub position: Vec3,
    pub intensity: Vec3, // RGB triple: has color and it's intensity
}

impl Light {
    pub fn new (position: Vec3, intensity: Vec3) -> Light{
        Light {position, intensity}
    }
}