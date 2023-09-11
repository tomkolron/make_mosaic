use crate::img_utils::{base64_to_img, get_wanted_color, img_to_base64, resize_img};
use image::{imageops, DynamicImage, ImageBuffer, Rgb, RgbImage};
use std::collections::hash_map::Entry;
use std::collections::HashMap;
use yew::prelude::*;

use crate::errors::{remove_errors, specified_error, unkown_error};

use chrono::offset::Local;
use web_sys::{window, Document, Window};

#[derive(Properties, PartialEq)]
pub struct MosaicProps {
    pub resize_size: String,
    pub dataset: Dataset,
    pub tile_size: u32,
    pub img: Callback<String>,
}

#[derive(Clone, PartialEq)]
pub struct Dataset {
    pub colors: Vec<[u8; 3]>,
    pub imgs: Vec<ImageBuffer<Rgb<u8>, Vec<u8>>>,
}

fn calculate_mosaic(
    dataset: Dataset,
    resize_size: String,
    input_img: String,
    tile_size: u32,
) -> Result<String, ()> {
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

    let mut cached_imgs: HashMap<&Rgb<u8>, image::ImageBuffer<Rgb<u8>, Vec<u8>>> = HashMap::new();

    // mosaic loop
    for (x, y, pixel) in input_img_resized.enumerate_pixels() {
        let tile_x = (x * tile_size) as i64;
        let tile_y = (y * tile_size) as i64;

        match cached_imgs.entry(pixel) {
            Entry::Occupied(e) => {
                imageops::overlay(&mut output_image, e.get(), tile_x, tile_y);
            }
            Entry::Vacant(_) => {
                let img_index = get_wanted_color(pixel, &dataset.colors);

                let tile_img = dataset.imgs[img_index].to_owned();

                imageops::overlay(&mut output_image, &tile_img, tile_x, tile_y);
                cached_imgs.insert(pixel, tile_img);
            }
        };
    }

    let dyn_output: DynamicImage = output_image.try_into().unwrap();

    Ok(img_to_base64(dyn_output.resize(
        1024,
        1024,
        imageops::FilterType::Nearest,
    )))
}

#[function_component(CreateMosiac)]
pub fn create_mosaic(props: &MosaicProps) -> Html {
    let dataset = props.dataset.clone();
    let resize_size = props.resize_size.clone();
    let tile_size = props.tile_size;
    let output_img_prop = props.img.clone();

    let create_mosaic = move |_| {
        let dataset = dataset.clone();
        let resize_size = resize_size.clone();

        let start_time = Local::now();
        let window: Window = window().unwrap();
        let document = window.document().unwrap();

        // set_img_loading(&document, true);

        remove_errors(&document);

        let input_img = Document::query_selector(&document, ".base64_decoder")
            .unwrap()
            .unwrap()
            .inner_html()
            .replace("data:image/png;base64,", "")
            .replace("data:image/jpeg;base64,", "");

        if input_img.is_empty() {
            return specified_error(&document, String::from("First upload a valid image"));
        }

        let output_img = match calculate_mosaic(dataset, resize_size, input_img, tile_size) {
            Ok(img) => img,
            Err(_) => return unkown_error(document),
        };

        output_img_prop.emit(output_img.clone());

        // let output_img_div = Document::query_selector(&document, ".img")
        //     .unwrap()
        //     .unwrap();
        //
        // // set image div background to the mosaic's base64
        // output_img_div
        //     .set_attribute("style", &format!("background-image: url({})", output_img))
        //     .unwrap();
        //
        // let publish_button = Document::query_selector(&document, ".publish")
        //     .unwrap()
        //     .unwrap();
        //
        // let download_button = Document::query_selector(&document, ".download")
        //     .unwrap()
        //     .unwrap();
        //
        // download_button.set_attribute("href", &output_img).unwrap();

        let time: f32 = (Local::now() - start_time).num_milliseconds() as f32 / 1000.;

        // download_button.set_class_name("download basic_button");
        // publish_button.set_class_name("publish basic_button");
        //
        // set_img_loading(&document, false);
        //
        Document::query_selector(&document, ".time")
            .unwrap()
            .unwrap()
            .set_inner_html(&format!("took: {}s", &time));
        //
        // Document::query_selector(&document, ".img")
        //     .unwrap()
        //     .unwrap()
        //     .set_class_name("img loaded");
    };

    html! {
        <button class="create" onclick={create_mosaic}>{ "Create mosaic" }</button>
    }
}
