use crate::components::set_img_loading;
use crate::img_utils::{base64_to_img, get_wanted_color, img_to_base64, resize_img};
use image::{imageops, DynamicImage, GenericImageView, RgbImage};
use reqwasm::http::{Method, Request};
use yew::prelude::*;

use crate::errors::{specified_error, unkown_error};

use chrono::offset::Local;
use hex::decode;
use web_sys::{window, Document, Window};

#[derive(Properties, PartialEq)]
pub struct MosaicProps {
    pub resize_size: String,
    pub dataset_name: String,
    pub tile_size: u32,
}

#[function_component(CreateMosiac)]
pub fn create_mosaic(props: &MosaicProps) -> Html {
    let dataset_name = props.dataset_name.clone();
    let resize_size = props.resize_size.clone();
    let tile_size = props.tile_size;

    let create_mosaic = {
        Callback::from(move |_| {
            let dataset_name = dataset_name.clone();
            let resize_size = resize_size.clone();

            wasm_bindgen_futures::spawn_local(async move {
                let start_time = Local::now();
                let window: Window = window().unwrap();
                let document = window.document().unwrap();

                set_img_loading(&document, true);

                let input_img = Document::query_selector(&document, ".base64_decoder")
                    .unwrap()
                    .unwrap()
                    .inner_html();

                Document::query_selector(&document, ".error")
                    .unwrap()
                    .unwrap()
                    .set_inner_html("");

                let output_img_div = Document::query_selector(&document, ".img")
                    .unwrap()
                    .unwrap();

                let dataset_colors_req = match Request::new("/api/get_colors")
                    .method(Method::POST)
                    .body(dataset_name.to_string())
                    .send()
                    .await
                {
                    Ok(dataset) => dataset.text().await.unwrap(),
                    Err(_e) => {
                        specified_error(
                            &document,
                            String::from("Couldn't connect to api try later"),
                        );
                        return;
                    }
                };

                let mut dataset_colors: Vec<[u8; 3]> = Vec::new();

                for hex in dataset_colors_req.split('\n') {
                    let rgb = decode(hex).unwrap();
                    let color: [u8; 3] = [rgb[0], rgb[1], rgb[2]];
                    dataset_colors.push(color);
                }

                let dataset_imgs = match Request::new("/api/get_imgs")
                    .method(Method::POST)
                    .body(dataset_name.to_string())
                    .send()
                    .await
                {
                    Ok(dataset) => dataset.text().await.unwrap(),
                    Err(_e) => {
                        specified_error(
                            &document,
                            String::from("Couldn't connect to api try later"),
                        );
                        return;
                    }
                };

                let base64_imgs: Vec<&str> = dataset_imgs.split('\n').collect();

                if input_img.is_empty() {
                    return specified_error(&document, String::from("First upload a valid image"));
                }

                // clean input image base64
                let input_img: DynamicImage = match base64_to_img(&input_img) {
                    Some(img) => img,
                    None => return unkown_error(document),
                };

                // resize image
                let resize_size_int: u32 = resize_size.parse().unwrap();
                let input_img_resized = resize_img(input_img, (resize_size_int, resize_size_int));

                // create empty image for mosaic
                let mut new_image =
                    RgbImage::new(resize_size_int * tile_size, resize_size_int * tile_size);

                // actual mosaic loop
                for y in 0..resize_size_int {
                    for x in 0..resize_size_int {
                        let tile_x = (x * tile_size) as i64;
                        let tile_y = (y * tile_size) as i64;

                        let pixel = input_img_resized.get_pixel(x, y);

                        let img_index =
                            get_wanted_color([pixel[0], pixel[1], pixel[2]], &dataset_colors);

                        let tile_img = match base64_to_img(base64_imgs[img_index]) {
                            Some(img) => img.to_rgb8(),

                            None => return unkown_error(document),
                        };

                        imageops::overlay(&mut new_image, &tile_img, tile_x, tile_y);
                    }
                }

                // convert mosiac into dynamic image
                let new_image_dynamic: DynamicImage = new_image.try_into().unwrap();

                // convert the dynamic image into base64
                let new_image_base64 = img_to_base64(new_image_dynamic);

                // set image div background to the mosaic's base64
                output_img_div
                    .set_attribute(
                        "style",
                        &format!("background-image: url({})", new_image_base64),
                    )
                    .unwrap();

                let download_button = Document::query_selector(&document, ".download")
                    .unwrap()
                    .unwrap();

                download_button
                    .set_attribute("href", &new_image_base64)
                    .unwrap();

                output_img_div
                    .set_attribute(
                        "style",
                        &format!("background-image: url({})", new_image_base64),
                    )
                    .unwrap();

                output_img_div.set_class_name("img");

                let time: f32 = (Local::now() - start_time).num_milliseconds() as f32 / 1000.;

                download_button.set_class_name("download");

                set_img_loading(&document, false);

                Document::query_selector(&document, ".time")
                    .unwrap()
                    .unwrap()
                    .set_inner_html(&format!("took: {}s", &time));

                Document::query_selector(&document, ".img")
                    .unwrap()
                    .unwrap()
                    .set_class_name("img loaded");
            });
        })
    };

    html! {
        <button class="create" onclick={create_mosaic}>{ "Create mosaic" }</button>
    }
}
