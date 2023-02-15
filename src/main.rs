use chrono::offset::Local;
use gloo_console::log;
use gloo_net::http::Request;
use image::{DynamicImage, GenericImageView, RgbImage};
use rand::Rng;
use yew::prelude::*;
mod img_utils;
use img_utils::{base64_to_img, get_wanted_color, img_to_base64, resize_img};

#[function_component]
fn App() -> Html {
    let base64_str = use_state(|| String::from(""));
    let data_set = use_state(|| None);
    let data_set_clone = data_set.clone();

    let avg_colors = use_state(|| None);
    let avg_colors_clone = avg_colors.clone();

    let input_img = use_state(|| None);
    let input_img_clone = input_img.clone();

    let tile_size: u32 = 16;

    let data_set_name = "emojis";
    let input_img_file = "tupac_64";

    wasm_bindgen_futures::spawn_local(async move {
        // get data set of images (tiles in the mosaic)
        let data_set_url = &format!("imgs/{}/base64.txt", data_set_name);
        let data_set_call = Request::get(data_set_url)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        data_set.set(Some(data_set_call));

        // get list of avrage color of each image
        let avg_color_url = &format!("imgs/{}/avg_colors.txt", data_set_name);
        let avg_colors_call = Request::get(avg_color_url)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        avg_colors.set(Some(avg_colors_call));

        // get input image
        let input_img_url = &format!("imgs/inputs/{}.txt", input_img_file);
        let input_img_call = Request::get(input_img_url)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        input_img.set(Some(input_img_call));
    });

    let test_time = {
        let base64_str = base64_str.clone();

        move |_| {
            let base64_imgs: Vec<&str> = data_set_clone.as_ref().unwrap().split("\n").collect();

            let mut avg_colors_vec: Vec<[u32; 3]> = Vec::new();
            for line in avg_colors_clone.as_ref().unwrap().split("\n") {
                let rgb: Vec<&str> = line.split(",").collect();
                let rgb_arr: [u32; 3] = [
                    rgb[0].parse().unwrap(),
                    rgb[1].parse().unwrap(),
                    rgb[2].parse().unwrap(),
                ];
                avg_colors_vec.push(rgb_arr);
            }

            let input_img = base64_to_img(&input_img_clone.as_ref().unwrap().replace("\n", ""));

            let mut new_image = RgbImage::new(
                input_img.dimensions().0 * tile_size,
                input_img.dimensions().1 * tile_size,
            );
            for y in 0..input_img.dimensions().0 {
                for x in 0..input_img.dimensions().1 {
                    let tile_x = (x * tile_size) as i64;
                    let tile_y = (y * tile_size) as i64;

                    let pixel = input_img.get_pixel(x, y);

                    let wanted_color = get_wanted_color(pixel, &avg_colors_vec);

                    let tile_img_base64 = String::from(base64_imgs[wanted_color]);
                    let tile_img = base64_to_img(&tile_img_base64).to_rgb8();

                    image::imageops::overlay(&mut new_image, &tile_img, tile_x, tile_y);

                    log!("pixel: {}, {} finished", x, y);
                }
            }
            let new_image_dynamic: DynamicImage = new_image.try_into().unwrap();

            let new_image_base64 = img_to_base64(new_image_dynamic);

            base64_str.set(new_image_base64);
        }
    };

    html! {
        <div>
            <button onclick={test_time}>{ "test mosaic" }</button>
            <img src={format!("{}", base64_str.as_str())}/>
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
