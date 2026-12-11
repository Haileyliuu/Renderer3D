# Renderer3D

A CPU ray tracer written in Rust for CS 116A. The renderer supports spheres,
planes, OBJ triangle meshes, textures, direct lighting, shadows, reflection,
refraction, Fresnel reflection, total internal reflection, Beer–Lambert
absorption, volume scattering, and mesh transformations.

![gummy-bear-render](saved_images/hero-final-image.png)

## Requirements

- Rust and Cargo
- A Rust toolchain compatible with edition 2024

Install Rust with [rustup](https://rustup.rs/), then verify the installation:

```bash
rustc --version
cargo --version
```

## Clone the repository

```bash
git clone https://github.com/Haileyliuu/Renderer3D.git
cd Renderer3D
```

The repository includes the OBJ models, textures, and sample PNG images needed
by the current scenes. Run commands from the repository root because the scene
files use relative paths such as `models/sitting_gummybear.obj`.

## Build

Build the project in debug mode:

```bash
cargo build
```

Build an optimized version for faster rendering:

```bash
cargo build --release
```

The optimized executable is created in `target/release/`.

## Run

Run the current scene in debug mode:

```bash
cargo run
```

For faster rendering, use:

```bash
cargo run --release
```

The current `main.rs` renders the gummy-bear scene from three camera angles
and saves the results as:

```text
images/image1.png
images/image2.png
images/image3.png
```

Existing files with those names may be overwritten.

The program does not currently take command-line arguments. To render another
scene, edit `src/main.rs` and change the active scene creation line. For
example:

```rust
let scene = scenes::gummy_bear::create()?;
```

Available scene modules include:

```rust
scenes::test_shapes::create()?
scenes::table_vase::create()?
scenes::earth::create()?
scenes::gummy_bear::create()?
```

Comment out the gummy-bear scene line and uncomment the scene you want to
render, then run:

```bash
cargo run --release
```

## Project structure

```text
src/
├── main.rs              # Selects a scene and saves rendered images
├── camera.rs            # Camera setup and primary-ray generation
├── film.rs              # Pixel buffer and PNG output
├── material.rs          # Materials, lights, and local shading
├── obj_loader.rs        # OBJ mesh loading
├── ray.rs               # Ray representation and transformations
├── render.rs            # Recursive ray tracing
├── texture.rs           # Image loading and texture sampling
├── shape.rs             # Shape trait and hit information
├── shape/
│   ├── plane.rs         # Plane intersections
│   ├── polymesh.rs      # Triangle-mesh intersections and transforms
│   └── sphere.rs        # Sphere intersections
└── scenes/
    ├── earth.rs
    ├── gummy_bear.rs
    ├── scene.rs
    ├── table_vase.rs
    └── test_shapes.rs

models/                  # OBJ models
textures/                # Texture images
images/                  # Rendered and sample images
saved_images/            # Final saved images
```

## Asset credits

The gummy-bear models used in the scene were downloaded from CGTrader:

- [Gummy bear model on CGTrader](https://www.cgtrader.com/items/4883082/download-page)
- [Creator page: Benii](https://www.cgtrader.com/designers/benii?utm_source=credit&utm_source=credit_item_page)

The model files included in this repository are used for this course project.
Please refer to the original CGTrader page for the creator's attribution and
license terms.

### Asset preparation

Before importing the models into the renderer, the gummy-bear meshes were
prepared in Blender. The triangle count was reduced to make CPU ray tracing
more manageable. Separate sitting and laying versions were also created by
moving and rotating the model in Blender, then exporting them as separate OBJ
files:

- `models/sitting_gummybear.obj`
- `models/laying_gummybear.obj`

## Dependencies

The project uses the following crates:

- [`glam`](https://crates.io/crates/glam) for vector, quaternion, and matrix math
- [`image`](https://crates.io/crates/image) for loading textures and writing PNG files
- [`rand`](https://crates.io/crates/rand) for random sampling utilities

Cargo downloads these dependencies automatically during the first build.

## Rendering features

The renderer includes:

- Perspective cameras
- Sphere, plane, and triangle-mesh intersections
- OBJ loading with vertex positions, normals, and UV coordinates
- Texture sampling and bilinear filtering
- Direct lighting and hard shadows
- Recursive reflection
- Refraction using Snell’s law
- Fresnel reflection using Schlick’s approximation
- Total internal reflection
- Object scale, rotation, and translation using `glam::Mat4`
- Beer–Lambert transmittance for absorption and out-scattering
- Approximate single-scattering volume effects

Mesh transformations are represented by a model matrix. Rays are transformed
into the mesh’s local coordinate system for intersection. Hit points and
normals are transformed back into world space before shading.

## Development commands

Run the test suite:

```bash
cargo test
```

Format the code:

```bash
cargo fmt
```

Check formatting without changing files:

```bash
cargo fmt -- --check
```

Run Clippy:

```bash
cargo clippy --all-targets --all-features
```

Clean compiled artifacts and rebuild:

```bash
cargo clean
cargo build --release
```

## Troubleshooting

### `cargo: command not found`

Install Rust with rustup and restart your terminal. Then check:

```bash
rustc --version
cargo --version
```

### Model or texture file not found

Run the program from the repository root:

```bash
cd Renderer3D
cargo run --release
```

Also verify that the path in the scene matches the file under `models/` or
`textures/`.

### Rendering is slow

Use the release build:

```bash
cargo run --release
```

The current renderer tests every triangle in a mesh for each ray, so large OBJ
models and high-resolution images can take a long time to render.

### Output images are not visible

Check the `images/` directory after the program finishes. The output paths are
relative to the directory from which Cargo is run, so the command should be
executed from the repository root.

## Academic references

[1] T. Whitted, “An improved illumination model for shaded display,”
*Communications of the ACM*, vol. 23, no. 6, pp. 343–349, 1980.
doi: 10.1145/358876.358882.

[2] C. Schlick, “An inexpensive BRDF model for physically-based rendering,”
*Computer Graphics Forum*, vol. 13, no. 3, pp. 233–246, 1994.
doi: 10.1111/1467-8659.1330233.

[3] Scratchapixel, “From the radiative transfer equation to the volume
rendering equation,” Scratchapixel. [Online]. Available:
https://www.scratchapixel.com/lessons/3d-basic-rendering/volume-rendering-for-developers/volume-rendering-summary-equations.html
[Accessed: Dec. 10, 2026].

[4] Scratchapixel, “Ray marching: Getting it right!,” Scratchapixel.
[Online]. Available:
https://www.scratchapixel.com/lessons/3d-basic-rendering/volume-rendering-for-developers/ray-marching-get-it-right.html
[Accessed: Dec. 10, 2026].