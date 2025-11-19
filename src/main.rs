use image::{ImageBuffer, Rgba};
use noiselib::{perlin::perlin_noise_2d, simplex::simplex_noise_2d, uniform::UniformRandomGen};

extern crate image;

fn main() {
    let width = 2880;
    let height = 1800;
    let filename = "output.png";
    let zoom1:f32 = 100.0;
    let zoom2:f32 = 2.0;
    let seed = 1;
    let mut rng = UniformRandomGen::new(seed);


    let colors:[[u8; 4]; 7] = [
        [0,0,0, 255], 
        [0,0,0, 255], 
        [0,0,0, 255], 
        [0,0,0, 255], 
        [0,0,0, 255], 
        [41, 51, 51, 255], 
        //[61, 101, 102, 255],
        //[61, 151, 153, 255],
        //[41, 201, 204, 255],
        [0, 151, 204, 255],
    ];

    let img = ImageBuffer::from_fn(width, height, |x, y| {
        let x = x as f32;
        let y = y as f32;
        let width = width as f32;

        let noise_val1 = simplex_noise_2d(
            &mut rng,
            x / width * zoom1,
            y / width * zoom1,
            seed,
        );
        let noise_val2 = simplex_noise_2d(
            &mut rng,
            x / width * zoom2,
            y / width * zoom2,
            seed,
        );
        let noise_val = (noise_val1 + noise_val2) / 2.0;
        let index = ((noise_val + 1.0) / 2.0 * (colors.len() as f32)).floor() as usize;
        Rgba(colors[index])
    });

    // Save the image to a file.
    img.save(filename).expect("Failed to save image");
    println!("Created image!");
}