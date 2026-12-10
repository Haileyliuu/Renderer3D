use glam::Vec3;

use crate::{camera::Camera, material::{Light, Material}, obj_loader, render, scenes::scene::Scene, shape::{Shape, plane::Plane, polymesh::PolyMesh, sphere::Sphere}, texture::Texture};

pub fn create() -> Result<Scene, Box<dyn std::error::Error>> {
    // height and width of png
    let aspect = 1.333;
    let width = 1024;
    let height = 768;

    // materials
    let red = Material::new(Vec3::new(0.8, 0.0, 0.0), Vec3::new(0.3, 0.3, 0.3), 100.0,Vec3::ZERO, Vec3::new(0.5, 0.5, 0.5), 1.0, Vec3::ZERO, 0.0, None);
    let yellow = Material::new(Vec3::new(1.0, 1.0, 0.0), Vec3::new(0.3, 0.3, 0.3), 100.0, Vec3::ZERO, Vec3::ZERO, 1.0, Vec3::ZERO, 0.0, None);
    let blue = Material::new(Vec3::new(0.2, 0.0, 0.9), Vec3::new(0.3, 0.3, 0.3), 100.0, Vec3::ZERO, Vec3::ZERO, 1.0, Vec3::ZERO, 0.0, None);
    let green = Material::new(Vec3::new(0.2, 0.8, 0.2), Vec3::new(0.3, 0.3, 0.3), 100.0, Vec3::ZERO, Vec3::ZERO, 1.0, Vec3::ZERO, 0.0, None);
    let light_gray = Material::new(Vec3::new(0.7294, 0.6784, 0.4745), Vec3::new(0.1, 0.1, 0.1), 8.0, Vec3::ZERO, Vec3::ZERO, 1.0, Vec3::ZERO, 0.0, None);
    let mirror = Material::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.3, 0.3, 0.3), 100.0, Vec3::ONE, Vec3::ZERO, 1.0, Vec3::ZERO, 0.0, None);
    const GLASS: Material = Material{k_d: Vec3::splat(0.02), k_s: Vec3::ONE, p: 140.0, k_m: Vec3::ZERO, k_t: Vec3::splat(0.95), ior: 1.5, absorption: Vec3::ZERO, scattering: 0.0, texture: None};
    const RED_GUMMY: Material = Material{k_d: Vec3::new(0.8, 0.0, 0.0), k_s: Vec3::ONE, p: 140.0, k_m: Vec3::ZERO, k_t: Vec3::splat(0.95), ior: 1.3, absorption: Vec3::new(0.0, 0.8, 0.8), scattering: 0.2, texture: None};
    const BLUE_GUMMY: Material = Material{k_d: Vec3::new(0.0, 0.5, 0.8), k_s: Vec3::ONE, p: 140.0, k_m: Vec3::ZERO, k_t: Vec3::splat(0.95), ior: 1.3, absorption: Vec3::new(0.8, 0.0, 0.0), scattering: 0.3, texture: None};
    const YELLOW_GUMMY: Material = Material{k_d: Vec3::new(1.0, 0.8, 0.3), k_s: Vec3::ONE, p: 140.0, k_m: Vec3::ZERO, k_t: Vec3::splat(0.95), ior: 1.3, absorption: Vec3::new(0.0, 0.0, 0.0), scattering: 0.3, texture: None};
    const GREEN_GUMMY: Material = Material{k_d: Vec3::new(0.0, 0.8, 0.8), k_s: Vec3::ONE, p: 140.0, k_m: Vec3::ZERO, k_t: Vec3::splat(0.95), ior: 1.3, absorption: Vec3::new(0.8, 0.0, 0.8), scattering: 0.3, texture: None};
    const NO_SCATTERING: Material = Material{k_d: Vec3::splat(0.02), k_s: Vec3::ONE, p: 140.0, k_m: Vec3::ZERO, k_t: Vec3::splat(0.95), ior: 1.0, absorption: Vec3::new(0.7, 0.0, 0.0), scattering: 0.0, texture: None};
    const SCATTERING: Material = Material{k_d: Vec3::splat(0.02), k_s: Vec3::ONE, p: 140.0, k_m: Vec3::ZERO, k_t: Vec3::splat(0.95), ior: 1.0, absorption: Vec3::new(0.7, 0.0, 0.0), scattering: 0.1, texture: None};

    let plane = Plane::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), light_gray.clone());


    let mut sitting_gummy_bear1 = obj_loader::load_obj("models/sitting_gummybear.obj").expect("Could not load OBJ file");
    let mut sitting_gummy_bear2 = obj_loader::load_obj("models/sitting_gummybear.obj").expect("Could not load OBJ file");
    let mut laying_gummy_bear1 = obj_loader::load_obj("models/laying_gummybear.obj").expect("Could not load OBJ file");
    let mut laying_gummy_bear2 = obj_loader::load_obj("models/laying_gummybear.obj").expect("Could not load OBJ file");
    
    sitting_gummy_bear1.set_material(RED_GUMMY);
    sitting_gummy_bear1.scale(1.5);
    sitting_gummy_bear1.translate(Vec3 { x: 5.0, y: 0.0, z: -2.0 });

    laying_gummy_bear1.set_material(BLUE_GUMMY);
    laying_gummy_bear1.scale(1.2);
    laying_gummy_bear1.translate(Vec3 { x: 1.0, y: 0.0, z: 3.0 }); // changed from 4

    sitting_gummy_bear2.set_material(YELLOW_GUMMY);
    sitting_gummy_bear2.rotate_y(90.0);
    sitting_gummy_bear2.translate(Vec3 { x: -5.0, y: 0.0, z: 0.0 });

    laying_gummy_bear2.set_material(GREEN_GUMMY);
    laying_gummy_bear2.rotate_y(225.0);
    laying_gummy_bear2.translate(Vec3 { x: -5.0, y: 0.0, z: -3.0 });


    let sphere1 = Sphere::new(1.2, Vec3::new(-6.0, 1.0, 0.0), GREEN_GUMMY);
    let sphere2 = Sphere::new(1.2, Vec3::new(4.0, 1.0, -3.0), BLUE_GUMMY);

    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(plane), Box::new(sitting_gummy_bear1), Box::new(sitting_gummy_bear2), Box::new(laying_gummy_bear1), Box::new(laying_gummy_bear2)];
    //let shapes: Vec<Box<dyn Shape>> = vec![Box::new(plane), Box::new(sphere1), Box::new(sphere2)];
    
    // lights
    let white_light = Light::new(Vec3::new(-5.0, 4.0, -2.0), Vec3::new(0.3, 0.4, 0.1)); // white light
    let blue_light = Light::new(Vec3::new(-4.0, 5.0, 3.0), Vec3::new(0.3, 0.3, 2.0)); // blue light
    let pink_light =  Light::new(Vec3::new(6.0, 5.0, -4.0), Vec3::new(1.0, 0.2, 1.0));
    let lights = vec![  blue_light, white_light, pink_light];
    //white_light, blue_light, pink_light

    // angle 1
    let camera1 = Camera::new(Vec3::new(0.0, 8.0, 8.0), 
                                    Vec3::new(0.0, 2.0, 0.0),
                                    aspect,
                                    60.0,
                                    Vec3::new(0.0, 1.0, 0.0));

    // angle 2
    let camera2 = Camera::new(Vec3::new(-4.0, 8.0, 8.0), 
                                    Vec3::new(0.0, 2.0, 0.0),
                                    aspect,
                                    60.0,
                                    Vec3::new(0.0, 1.0, 0.0));

    // angle 3
    let camera3 = Camera::new(Vec3::new(0.0, 1.0, 10.0), 
                                    Vec3::new(0.0, 2.0, 0.0),
                                    aspect,
                                    60.0,
                                    Vec3::new(0.0, 1.0, 0.0));
    
    let cameras = vec![camera1, camera2, camera3];
    Ok(Scene {cameras, shapes, lights})
}