use base64_light::*;
use gloo_console::log;
use image::{
    imageops::FilterType, DynamicImage, EncodableLayout, GenericImageView, ImageError, ImageFormat,
    ImageOutputFormat, Rgba,
};
use num::integer::Roots;
use std::io::Cursor;

// Takes and image and a 2 u32 vector and returns a base64 string of the resized image
pub fn resize_img(mut img: DynamicImage, output_size: (u32, u32)) -> DynamicImage {
    let mut resize_size: (u32, u32) = output_size;
    let mut crop_size = (0, 0);

    if img.dimensions().0 > img.dimensions().1 {
        resize_size.0 = img.dimensions().0 - (img.dimensions().1 - output_size.0);
    } else {
        resize_size.1 = img.dimensions().1 - (img.dimensions().0 - output_size.1);
    }

    if img.dimensions().0 > img.dimensions().1 {
        crop_size = (output_size.0 / 4, 0);
    } else if img.dimensions().1 > img.dimensions().0 {
        crop_size = (0, output_size.1 / 4);
    }

    img = img
        .resize(resize_size.0, resize_size.1, FilterType::Nearest)
        .crop_imm(crop_size.0, crop_size.1, output_size.0, output_size.1);
    img
}

pub fn img_to_base64(img: DynamicImage) -> String {
    let mut img_bytes: Vec<u8> = Vec::new();
    img.write_to(&mut Cursor::new(&mut img_bytes), ImageOutputFormat::Png)
        .unwrap();
    let res_base64 = base64_encode_bytes(&img_bytes);
    format!("data:image/png;base64,{}", res_base64)
}

pub fn base64_to_img(base64_img: &str) -> Result<DynamicImage, String> {
    let mut image_format: ImageFormat;
    let mut base64_bytes = String::new();
    if base64_img.contains("data:image/png;base64,") {
        image_format = ImageFormat::Png;
        base64_bytes = base64_img.replace("data:image/png;base64,", "");
    } else if base64_img.contains("data:image/jpeg;base64,") {
        image_format = ImageFormat::Jpeg;
        base64_bytes = base64_img.replace("data:image/jpeg;base64,", "");
    } else {
        return Err(String::from("No valid base64 tag"));
    }
    let bytes = base64_decode(&base64_bytes);

    let output_img: DynamicImage =
        match image::load_from_memory_with_format(bytes.as_bytes(), image_format) {
            Ok(img) => img,
            Err(_e) => return Err(String::from("invalid image")),
        };

    Ok(output_img)
}

// Takes a Rgba color and a vector of colors and returns the closest color to the to the single Rgba value
pub fn get_wanted_color(wanted_color: Rgba<u8>, colors: &Vec<[u32; 3]>) -> usize {
    let mut min_distance = 0;
    let mut min_index: usize = 0;

    for (i, color) in colors.iter().enumerate() {
        let distance = ((wanted_color[0] as i32 - color[0] as i32).pow(2)
            + (wanted_color[1] as i32 - color[1] as i32).pow(2)
            + (wanted_color[2] as i32 - color[2] as i32).pow(2))
        .sqrt();

        if distance < min_distance || i == 0 {
            min_distance = distance;
            min_index = i;
        }
    }
    min_index
}
