use std::net::Incoming;

use glam::{Vec3, camera};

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

            let mut color_vec = trace_ray(&ray, 0, shapes, lights, background, None);
            color_vec = color_vec.clamp(Vec3::ZERO, Vec3::ONE);
                    
            let color = Color::new(color_vec.x, color_vec.y, color_vec.z, 1.0);
            film.set_pixel(x, y, color);
        }
    }

    return film;
}

// trace ray for reflection and refraction
fn trace_ray(ray: &Ray, depth: u32, shapes: &[Box<dyn Shape>], lights: &[Light], background: Vec3, previous_hit: Option<&Hit>) -> Vec3 {

    if depth > MAX_DEPTH {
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

    // get color from blinn phong shading, subtract k_m and k_t from it
    let local_color = material.shade_pixel(view_direction, &hit, shapes, lights);
    let local_weight = (Vec3::ONE - material.k_m - material.k_t).max(Vec3::ZERO);
    let mut final_color = local_weight * local_color;

    let d = ray.get_direction().normalize();
    let outward_normal = hit.n.normalize();

    // t = epsilon, to avoid hitting the same surface it is leaving from
    let t = 0.0001;
    
    // reflection
    if material.k_m != Vec3::ZERO {
        // direction of reflection ray
        let r = reflect(d, outward_normal);
        
        let reflected_ray = Ray::new(hit.p + t*r, r.normalize());

        // recursion to get reflected color
        let reflected_color = trace_ray(&reflected_ray, depth + 1, shapes, lights, background, Some(&hit));

        // more k_m, less k_d
        final_color += material.k_m * reflected_color;
    }

    // refraction
    if material.k_t != Vec3::ZERO {
        let entering = d.dot(outward_normal) < 0.0;
        // flip n_f to face incoming ray; eta air -> material if entering, material -> air if exiting
        let (n_f, eta) = if entering {(outward_normal, 1.0 / material.ior)} else {(-outward_normal, material.ior / 1.0)};

        let r = reflect(d, n_f);
        let reflected_ray = Ray::new(hit.p + t*r, r.normalize());
        let mut amount_reflected = 1.0; // total internal reflection

        // for absorption, the longer inside the object, the more light is absorbed
        // if not entering, this means ray is inside the object, so calculate the distance of the ray
        let distance_inside = if !entering {if let Some(prev_hit) = previous_hit {(hit.p - prev_hit.p).length()} else {0.0}} else {0.0};
        // transmittance is the fraction of light that remains after traveling through a material
        // Beer lambert absorption: T = e ^ (-sigma_t * d)
        // T = transmittance (light that survives material), sigma_t = extinction (loss of light), d = distance
        let sigma_t = material.absorption + material.scattering; // absorption + out-scattering
        let transmittance = Vec3::new(
            (-sigma_t.x * distance_inside).exp(),
            (-sigma_t.y * distance_inside).exp(),
            (-sigma_t.z * distance_inside).exp(),
        );

        // in-scattering
        let phase_function = 1.0 / (4.0 * std::f32::consts::PI);
        let scatter_point = if !entering {if let Some(prev_hit) = previous_hit {prev_hit.p + (hit.p - prev_hit.p) * 0.5} else {hit.p}} else {hit.p};
        let mut incoming_light = Vec3::ZERO;

        for light in lights {
            let distance_to_light = (light.position - scatter_point).length();
            incoming_light += (light.intensity) / (distance_to_light * distance_to_light);
        }

        let scatter_fraction = material.scattering / sigma_t.max(Vec3::splat(0.0001)); // to avoid divide by 0
        let volume_gain = 200.0;

        let scattered_light = volume_gain * scatter_fraction * phase_function * incoming_light * (Vec3::ONE - transmittance);
        final_color += scattered_light;

        // calculate refracted direction with Snell's law
        if let Some(refracted_direction) = refract(d, n_f, eta) {
            // if there is refraction, calculate amt reflected w schlick
            amount_reflected = schlick(fresnel_cos(d, refracted_direction, n_f, entering).clamp(0.0, 1.0), material.ior);

            let refracted_ray = Ray::new(hit.p + t * refracted_direction, refracted_direction.normalize());

            final_color += material.k_t * (1.0 - amount_reflected) * transmittance * trace_ray(&refracted_ray, depth + 1, shapes, lights, background, Some(&hit));
        }

        // if no refraction, amount_reflected = 1.0 -> total internal reflection
        let reflected_transmittance = if entering {Vec3::ONE} else {transmittance}; // if reflected inside (total internal reflection)
        final_color += material.k_t * amount_reflected * reflected_transmittance * trace_ray(&reflected_ray, depth + 1, shapes, lights, background, Some(&hit));

    }

    final_color
}

// reflect the direction 'd' about the unit normal 'n'
fn reflect(d: Vec3, n: Vec3) -> Vec3 {
    d - 2.0 * d.dot(n) * n
}

/// Refract unit direction `d` through the unit normal `n` (which faces the
/// side `d` comes from). `eta` = n / n_t. None: no refracted direction exists.
/// returns the direction of the refracted ray, unless it doesn't exist
fn refract(d: Vec3, n: Vec3, eta: f32) -> Option<Vec3> {
    let cos_theta = -d.dot(n); // > 0 for a ray coming in
    let k = 1.0 - eta * eta * (1.0 - cos_theta * cos_theta); // check for total internal reflection
    if k < 0.0 {
        return None; // sin(phi) > 1 - see later
    }
    let tangent = eta * (d + cos_theta * n); // scaled tangent part
    Some(tangent - k.sqrt() * n) // minus cos(phi) n
}
// glam has it too: d.refract(n, eta) returns Vec3::ZERO instead of None on TIR


/// Schlick's approximation of the Fresnel reflectance R(theta)
/// calculates how much is reflected (R) and how much is refracted (1 - R) from angle of incoming ray
/// 'cos_theta': cosine of the angle on the AIR side (0..1); n_t`: IOR of the glass.
fn schlick(cos_theta: f32, n_t: f32) -> f32 {
    let r0 = ((n_t - 1.0) / (n_t + 1.0)).powi(2); // head on reflectance: 0.04 for glass
    r0 + (1.0 - r0) * (1.0 - cos_theta).powi(5)
}
// glass: schlick(cos 0°) = 0.04, (cos 60°) = 0.07, (cos 80°) = 0.41, (cos 90°) = 1.00

// which cosine to feed Schlick: going IN, the incident angle theta;
//                               going OUT, the angle of the refracted ray t (that is the air side)
fn fresnel_cos(d: Vec3, t: Vec3, n_f: Vec3, entering: bool) -> f32 {
    // d: ray towards surface,  t: ray after refraction, n_f: normal 
    if entering { -d.dot(n_f) } else { -t.dot(n_f) }
}