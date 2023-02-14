use gloo_console::log;
use image::{
    imageops::FilterType, DynamicImage, EncodableLayout, GenericImageView, ImageBuffer,
    ImageFormat, ImageOutputFormat, Rgba,
};
use num::integer::Roots;
use std::io::Cursor;

// Takes and image and a 2 u32 vector and returns a base64 string of the resized image
pub fn resize_img(mut img: DynamicImage, output_size: (u32, u32)) -> DynamicImage {
    let mut resize_size: (u32, u32) = output_size;

    if img.dimensions().0 > img.dimensions().1 {
        resize_size.0 = img.dimensions().0 - (img.dimensions().1 - output_size.0);
    } else {
        resize_size.1 = img.dimensions().1 - (img.dimensions().0 - output_size.1);
    }

    img = img
        .resize(resize_size.0, resize_size.1, FilterType::Nearest)
        .crop(0, 0, output_size.0, output_size.1);
    img
}

pub fn img_to_base64(img: DynamicImage) -> String {
    let mut img_bytes: Vec<u8> = Vec::new();
    img.write_to(&mut Cursor::new(&mut img_bytes), ImageOutputFormat::Png)
        .unwrap();
    let res_base64 = base64::encode(img_bytes);
    format!("data:image/png;base64,{}", res_base64)
}

pub fn base64_to_img(base64_img: String) -> DynamicImage {
    let base64_img = base64_img.replace("data:image/png;base64,", "");
    let bytes = base64::decode(base64_img).unwrap();
    let img = image::load_from_memory_with_format(bytes.as_bytes(), ImageFormat::Png).unwrap();

    img
}

// // Takes an image an returns the avrage color of it
// pub fn get_img_avg_color(img: &DynamicImage) -> [u32; 3] {
//     // Get the avrage color of the image
//     let mut avg_color: [u32; 3] = [0, 0, 0];
//     let image_size = img.dimensions();
//
//     for y in 0..image_size.0 {
//         for x in 0..image_size.1 {
//             let pixel = img.get_pixel(x, y);
//
//             for i in 0..avg_color.len() {
//                 avg_color[i] = avg_color[i] + (pixel[i] as u32);
//             }
//         }
//     }
//
//     for i in 0..avg_color.len() {
//         avg_color[i] = avg_color[i] / (image_size.0 * image_size.1);
//     }
//
//     avg_color
// }
//
// // Takes a Rgba color and a vector of colors and returns the closest color to the to the single Rgba value
// pub fn get_wanted_color(wanted_color: Rgba<u8>, colors: &Vec<[u32; 3]>) -> usize {
//     let mut min_distance = 0;
//     let mut min_index: usize = 0;
//
//     for (i, color) in colors.iter().enumerate() {
//         let distance = ((wanted_color[0] as i32 - color[0] as i32).pow(2)
//             + (wanted_color[1] as i32 - color[1] as i32).pow(2)
//             + (wanted_color[2] as i32 - color[2] as i32).pow(2))
//         .sqrt();
//
//         if distance < min_distance || i == 0 {
//             min_distance = distance;
//             min_index = i;
//         }
//     }
//     min_index
// }
