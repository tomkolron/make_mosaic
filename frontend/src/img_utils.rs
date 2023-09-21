use base64_light::*;
use image::{
    imageops::FilterType, DynamicImage, EncodableLayout, GenericImageView, ImageOutputFormat,
};
use image::{ImageBuffer, Rgb};
use kd_tree::KdIndexTree3;
use num::abs;
use std::io::Cursor;

// Takes and image and a 2 u32 vector and returns a base64 string of the resized image
pub fn resize_img(img: DynamicImage, output_size: u32) -> ImageBuffer<image::Rgb<u8>, Vec<u8>> {
    let mut resize_size = (output_size, output_size);
    if img.dimensions().0 > img.dimensions().1 {
        resize_size.0 = img.dimensions().0 - (img.dimensions().1 - output_size);
    } else {
        resize_size.1 = img.dimensions().1 - (img.dimensions().0 - output_size);
    }

    let (crop_size, resize_size) = match img.dimensions() {
        d if d.0 > d.1 => (
            // crop size
            (output_size / 4, 0),
            // resize size
            (d.0 - (d.1 - output_size), output_size),
        ),
        d if d.0 < d.1 => (
            // crop size
            (0, output_size / 4),
            // resize size
            (output_size, d.1 - (d.0 - output_size)),
        ),
        _ => ((0, 0), (output_size, output_size)),
    };

    let img = img
        .resize(resize_size.0, resize_size.1, FilterType::Nearest)
        .crop_imm(crop_size.0, crop_size.1, output_size, output_size);
    img.to_rgb8()
}

pub fn img_to_base64(img: DynamicImage) -> String {
    let mut img_bytes: Vec<u8> = Vec::new();
    img.write_to(
        &mut Cursor::new(&mut img_bytes),
        ImageOutputFormat::Jpeg(100),
    )
    .unwrap();
    let res_base64 = base64_encode_bytes(&img_bytes);
    format!("data:image/jpeg;base64,{}", res_base64)
}

pub fn base64_to_img(base64_img: &str) -> Option<ImageBuffer<Rgb<u8>, Vec<u8>>> {
    let bytes = base64_decode(base64_img);

    image::load_from_memory(bytes.as_bytes())
        .ok()
        .map(|img| img.to_rgb8())
}

// Takes a Rgba color and a vector of colors and returns the closest color to the to the single Rgba value

pub fn get_wanted_color(wanted_color: &[u8; 3], tree: &KdIndexTree3<[i32; 3]>) -> usize {
    let wanted_color = [
        wanted_color[0] as i32,
        wanted_color[1] as i32,
        wanted_color[2] as i32,
    ];
    *tree.nearest(&wanted_color).unwrap().item
}

// pub fn get_wanted_color(wanted_color: &[u8; 3], colors: &[[i32; 3]]) -> usize {
//     let mut min_distance: (usize, i32) = (0, 0);
//
//     for (i, color) in colors.iter().enumerate() {
//         let distance = get_color_distance(wanted_color, color);
//
//         // if distance <= 20 {
//         //     return i;
//         // }
//         if i == 0 || min_distance.1 > distance {
//             min_distance = (i, distance);
//         }
//     }
//     min_distance.0
// }
//
// fn get_color_distance(color_one: &[u8; 3], color_two: &[i32; 3]) -> i32 {
//     abs(color_one[0] as i32 - color_two[0])
//         + abs(color_one[1] as i32 - color_two[1])
//         + abs(color_one[2] as i32 - color_two[2])
// }
