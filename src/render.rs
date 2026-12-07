use glam::Vec3;

use crate::{camera::Camera, film::{Color, Film}, material::Light, ray::Ray, shape::{self, Hit, Shape}};

const MAX_DEPTH: u32 = 4;

pub fn render_scene(camera: &Camera, width: u32, height: u32, shapes: &[Box<dyn Shape>], lights: &[Light], background: Vec3) -> Film{
    let mut film = Film::new(width, height);
    let background = background;

    for y in 0..height {
        for x in 0..width {
            // normalize (x, y)
            let s = (x as f32 + 0.5) / width as f32;
            let t = 1.0 - (y as f32 + 0.5) / height as f32;

            let ray = camera.get_ray(s,t);

            let mut color_vec = trace_ray(&ray, 0, shapes, lights, background);
            color_vec = color_vec.clamp(Vec3::ZERO, Vec3::ONE);
                    
            let color = Color::new(color_vec.x, color_vec.y, color_vec.z, 1.0);
            film.set_pixel(x, y, color);
        }
    }

    return film;
}

// trace ray for reflection
fn trace_ray(ray: &Ray, depth: u32, shapes: &[Box<dyn Shape>], lights: &[Light], background: Vec3) -> Vec3 {

    if depth >= MAX_DEPTH {
        return Vec3::ZERO;
    }

    // find the closest hit, with ray and shapes
    let mut closest_hit: Option<Hit> = None;
    let mut closest_shape_index = 0;
    let mut min_t = f32::MAX;

    for (i, shape) in shapes.iter().enumerate() {
        if let Some(hit) = shape.hit(&ray, 0.0, 20.0) {
            if hit.get_t() < min_t {
                min_t = hit.get_t();
                closest_hit = Some(hit);
                closest_shape_index = i;
            }
        }
    }

    // if there is a hit, hit = hit, else, return background
    let hit = match closest_hit {Some(hit) => hit, None => return background};
    let material = shapes[closest_shape_index].get_material();
    
    // direction from hit point to ray origin
    let view_direction = -ray.get_direction();

    // get color from blinn phong shading
    let local_color = material.shade_pixel(view_direction, &hit, shapes, lights);
    let mut final_color = local_color;
    
    // reflection
    if material.k_m != Vec3::ZERO && depth < MAX_DEPTH {
        let d = ray.get_direction().normalize();
        let n = hit.n.normalize();

        // direction of reflection ray
        let r = reflect(d, n);

        // t = epsilon, to avoid hitting the same surface it is leaving from
        let t = 0.0001;
        
        let reflected_ray = Ray::new(hit.p + t*r, r.normalize());

        // recursion to get reflected color
        let reflected_color = trace_ray(&reflected_ray, depth + 1, shapes, lights, background);

        // more k_m, less k_d
        final_color = (Vec3::ONE - material.k_m) * local_color + material.k_m * reflected_color;
    }

    final_color
}

// reflect the direction 'd' about the unit normal 'n'
fn reflect(d: Vec3, n: Vec3) -> Vec3 {
    d - 2.0 * d.dot(n) * n
}