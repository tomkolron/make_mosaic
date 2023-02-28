use gloo_console::log;
use image::{DynamicImage, GenericImageView, RgbImage};
use reqwasm::http::Request;
use wasm_bindgen::JsCast;
use yew::prelude::*;

mod img_utils;
use img_utils::{base64_to_img, get_wanted_color, img_to_base64};

use js_sys::Function;
use web_sys::{window, Document, FileReader, HtmlInputElement};
// use web_sys::{Blob, EventListener, File, FileList, FileReader, HtmlInputElement};

#[function_component]
fn App() -> Html {
    let mosaic_output = use_state(|| String::from(""));

    let dataset_name = use_state(|| None);
    let dataset_name_clone = dataset_name.clone();

    let tile_size: u32 = 16;

    let handle_file_input = Callback::from(move |event: Event| {
        let value = event
            .target()
            .unwrap()
            .unchecked_into::<HtmlInputElement>()
            .files()
            .unwrap()
            .get(0)
            .unwrap();

        let reader = FileReader::new().unwrap();

        reader.read_as_data_url(&value).unwrap();

        // let function =
        //     Function::new_with_args("reader", "console.log(reader.currentTarget.result);");
        let function = Function::new_with_args(
            "reader",
            "document.querySelector('.base64_decoder').innerHTML = reader.currentTarget.result;",
        );
        // let function = Function::new_with_args(
        //     "reader",
        //     "document.querySelector('input[type=text]').value = reader.currentTarget.result;",
        // );

        reader.set_onload(Some(&function));
    });

    let handle_dataset_select = Callback::from(move |event: InputEvent| {
        let value = event
            .target()
            .unwrap()
            .unchecked_into::<HtmlInputElement>()
            .value();
        dataset_name.set(Some(value));
    });

    let create_mosaic = {
        let mosaic_output = mosaic_output.clone();
        let dataset_name = dataset_name_clone.clone();

        Callback::from(move |_| {
            let mosaic_output = mosaic_output.clone();
            let data_set_name = dataset_name.clone();

            wasm_bindgen_futures::spawn_local(async move {
                let window = window().unwrap();
                let document = window.document().unwrap();

                let input_img = Document::query_selector(&document, ".base64_decoder")
                    .unwrap()
                    .unwrap()
                    .inner_html();

                let output_img_div = Document::query_selector(&document, ".img")
                    .unwrap()
                    .unwrap();
                // output_img_div.set_inner_html("loading ...");
                output_img_div.set_class_name("img loading");

                let loading_anim = Document::query_selector(&document, ".loading_anim")
                    .unwrap()
                    .unwrap();
                loading_anim.set_class_name("loading_anim");

                // get data set of images (tiles in the mosaic)
                let data_set_url = &format!("imgs/{}/base64.txt", data_set_name.as_ref().unwrap());
                let data_set = Request::get(data_set_url)
                    .send()
                    .await
                    .unwrap()
                    .text()
                    .await
                    .unwrap();

                // get list of avrage color of each image
                let avg_color_url =
                    &format!("imgs/{}/avg_colors.txt", data_set_name.as_ref().unwrap());
                let avg_colors = Request::get(avg_color_url)
                    .send()
                    .await
                    .unwrap()
                    .text()
                    .await
                    .unwrap();

                // Split data_set images into vector
                let base64_imgs: Vec<&str> = data_set.split("\n").collect();

                // Split avrage color into vector
                let mut avg_colors_vec: Vec<[u32; 3]> = Vec::new();
                for line in avg_colors.split("\n") {
                    let rgb: Vec<&str> = line.split(",").collect();
                    let rgb_arr: [u32; 3] = [
                        rgb[0].parse().unwrap(),
                        rgb[1].parse().unwrap(),
                        rgb[2].parse().unwrap(),
                    ];
                    avg_colors_vec.push(rgb_arr);
                }

                // clean input image base64
                let input_img: DynamicImage = match base64_to_img(&input_img) {
                    Ok(img) => img,
                    Err(err) => {
                        log!(format!("there was an error decoding your base64: {}", err));
                        RgbImage::new(64, 64).into()
                    }
                };

                // create empty image for mosaic
                let mut new_image = RgbImage::new(
                    input_img.dimensions().0 * tile_size,
                    input_img.dimensions().1 * tile_size,
                );

                // actual mosaic loop
                for y in 0..input_img.dimensions().0 {
                    for x in 0..input_img.dimensions().1 {
                        let tile_x = (x * tile_size) as i64;
                        let tile_y = (y * tile_size) as i64;

                        let pixel = input_img.get_pixel(x, y);

                        let wanted_color = get_wanted_color(pixel, &avg_colors_vec);

                        let tile_img_base64 = String::from(base64_imgs[wanted_color]);
                        let tile_img = base64_to_img(&tile_img_base64).unwrap().to_rgb8();

                        image::imageops::overlay(&mut new_image, &tile_img, tile_x, tile_y);
                    }
                }
                // convert mosiac into dynamic image
                let new_image_dynamic: DynamicImage = new_image.try_into().unwrap();

                // convert the dynamic image into base64
                let new_image_base64 = img_to_base64(new_image_dynamic);

                // set the base64 that will be displayed
                mosaic_output.set(new_image_base64);

                // output_img_div.set_inner_html("");
                output_img_div.set_class_name("img");

                Document::query_selector(&document, ".download")
                    .unwrap()
                    .unwrap()
                    .set_class_name("download");

                loading_anim.set_class_name("loading_anim hidden");
            });
        })
    };

    html! {
        <>
            <div class="content">
                <div class={"img"} style={format!("background-image: url({})", mosaic_output.as_str())}>
                    <div class="loading_anim hidden"></div>
                </div>
                <a class="download hidden" href={format!("{}", mosaic_output.as_str())} download={"download.png"}>{"download image"}</a>
            </div>

            <div class="footer">
                <div class="base64_decoder" style="display: none;"></div>
                <input class="input_file" type="file" onchange={handle_file_input} accept="image/png, image/jpeg"/>
                <select class="dataset_select" oninput={handle_dataset_select}>
                    <option value="" selected=true>{"select"}</option>
                    <option value="emojis">{"emojis"}</option>
                    <option value="cats">{"cats"}</option>
                </select>
                <button class="create" onclick={create_mosaic}>{ "create mosaic" }</button>
            </div>
        </>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
