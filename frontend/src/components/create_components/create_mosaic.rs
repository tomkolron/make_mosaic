use crate::img_utils::{base64_to_img, get_wanted_color, img_to_base64, resize_img};
use image::{imageops, DynamicImage, ImageBuffer, Pixel, Rgb, RgbImage};
use oklab::{oklab_to_srgb, srgb_to_oklab, Oklab, RGB};
use std::collections::{hash_map::Entry, HashMap};
use yew::prelude::*;

use crate::errors::{remove_errors, specified_error, unkown_error};

use chrono::offset::Local;
use kd_tree::KdTree3;
use web_sys::{window, Document, Window};

pub type Dataset = HashMap<[i32; 3], ImageBuffer<Rgb<u8>, Vec<u8>>>;

#[derive(Properties, PartialEq)]
pub struct MosaicProps {
    pub resize_size: String,
    pub dataset: Dataset,
    pub tile_size: u32,
    pub output_img_handler: Callback<String>,
    pub output_time_handler: Callback<f32>,
}

fn calculate_mosaic(
    dataset: Dataset,
    resize_size: String,
    input_img: String,
    tile_size: u32,
) -> Result<(String, f32), ()> {
    let start_time = Local::now();

    // clean input image base64
    let input_img = match base64_to_img(&input_img) {
        Some(img) => img,
        None => return Err(()),
    };

    // resize image
    let resize_size_int: u32 = resize_size.parse().unwrap();
    let input_img_resized = resize_img(input_img.try_into().unwrap(), resize_size_int);

    // create empty image for mosaic
    let mut output_image = RgbImage::new(resize_size_int * tile_size, resize_size_int * tile_size);

    // initilize cache
    let mut cached_imgs: HashMap<[i32; 3], [i32; 3]> = HashMap::new();

    let tree = KdTree3::build(dataset.keys().cloned().collect::<Vec<[i32; 3]>>());

    for (x, y, pixel) in input_img_resized.enumerate_pixels() {
        let tile_x = (x * tile_size) as i64;
        let tile_y = (y * tile_size) as i64;
        let pixel = [pixel[0] as i32, pixel[1] as i32, pixel[2] as i32];

        match cached_imgs.entry(pixel) {
            Entry::Occupied(e) => {
                imageops::overlay(&mut output_image, &dataset[e.get()], tile_x, tile_y);
            }
            Entry::Vacant(_) => {
                let pixel = srgb_to_oklab(RGB::new(pixel[0] as u8, pixel[1] as u8, pixel[2] as u8));
                let pixel = [
                    (pixel.l * 1000.) as i32,
                    (pixel.a * 1000.) as i32,
                    (pixel.b * 1000.) as i32,
                ];
                let wanted_color = get_wanted_color(&pixel, &tree);

                let tile_img = &dataset[&wanted_color];

                imageops::overlay(&mut output_image, tile_img, tile_x, tile_y);
                cached_imgs.insert(pixel, wanted_color);
            }
        };
    }

    let dyn_output: DynamicImage = output_image.try_into().unwrap();

    let base64_img = img_to_base64(dyn_output.resize(1024, 1024, imageops::FilterType::Nearest));
    let time: f32 = (Local::now() - start_time).num_milliseconds() as f32 / 1000.;

    Ok((base64_img, time))
}

#[function_component(CreateMosiac)]
pub fn create_mosaic(props: &MosaicProps) -> Html {
    let dataset = props.dataset.clone();
    let resize_size = props.resize_size.clone();
    let tile_size = props.tile_size;
    let output_time_handler = props.output_time_handler.clone();
    let output_img_prop = props.output_img_handler.clone();

    let create_mosaic = move |_| {
        let dataset = dataset.clone();
        let resize_size = resize_size.clone();

        let window: Window = window().unwrap();
        let document = window.document().unwrap();

        remove_errors(&document);

        let input_img_raw = Document::query_selector(&document, ".base64_decoder")
            .unwrap()
            .unwrap()
            .inner_html();
        let input_img = input_img_raw.split(',').collect::<Vec<&str>>();
        let input_img = input_img.last();

        if input_img.is_none() || input_img.unwrap().is_empty() {
            return specified_error(&document, String::from("First upload a valid image"));
        }
        let (output_img, time) = match calculate_mosaic(
            dataset,
            resize_size,
            input_img.unwrap().to_string(),
            tile_size,
        ) {
            Ok((img, time)) => (img, time),
            Err(_) => {
                return unkown_error(document);
            }
        };

        output_img_prop.emit(output_img.clone());
        output_time_handler.emit(time)
    };

    html! {
        <>
        <button class="create" onclick={create_mosaic}>{ "Create mosaic" }</button>
        <div class="ascii"></div>
        </>
    }
}
