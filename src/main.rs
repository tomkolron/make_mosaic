use chrono::offset::Local;
use gloo_console::log;
use gloo_net::http::Request;
use image::{DynamicImage, RgbImage};
use rand::Rng;
use yew::prelude::*;
mod img_utils;
use img_utils::{base64_to_img, img_to_base64, resize_img};

#[function_component]
fn App() -> Html {
    let exec_time = use_state(|| String::from(""));
    let base64_str = use_state(|| String::from(""));
    let data_set = use_state(|| None);
    let data_set_clone = data_set.clone();
    let tile_size: u32 = 16;
    let data_set_name = "emojis";

    wasm_bindgen_futures::spawn_local(async move {
        let data_set_url = &format!("imgs/{}/{}.txt", data_set_name, data_set_name);
        let data_set_call = Request::get(data_set_url)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap();
        data_set.set(Some(data_set_call));
    });

    let test_time = {
        let base64_str = base64_str.clone();

        move |_| {
            let mut base64_imgs: Vec<&str> = Vec::new();

            for line in data_set_clone.as_ref().unwrap().split("\n") {
                base64_imgs.push(line);
            }
            let mut rand = rand::thread_rng();
            let mut new_image = RgbImage::new(1024, 1024);
            for x in 0..64 {
                for y in 0..64 {
                    let tile_x = (x * tile_size) as i64;
                    let tile_y = (y * tile_size) as i64;

                    let rand_emoji_base64 =
                        String::from(base64_imgs[rand.gen_range(0..base64_imgs.len() - 1)]);
                    let rand_emoji = base64_to_img(rand_emoji_base64).to_rgb8();
                    image::imageops::overlay(&mut new_image, &rand_emoji, tile_x, tile_y);

                    println!("pixel: {}, {} finished", x, y);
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
            <div style={format!("width: 1024px; height: 1024px; background: url({});", base64_str.as_str())}></div>
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
