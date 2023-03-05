use gloo_console::log;
use image::{DynamicImage, GenericImageView, RgbImage};
use reqwasm::http::{Headers, Method, Request};
use wasm_bindgen::JsCast;
use yew::prelude::*;

mod img_utils;
use img_utils::{base64_to_img, img_to_base64, resize_img};

use chrono::offset::Local;
use js_sys::Function;
use web_sys::{window, Document, FileReader, HtmlInputElement, Window};

#[function_component]
fn App() -> Html {
    let mosaic_output = use_state(|| String::from(""));

    let dataset_name = use_state(|| None);
    let dataset_name_clone = dataset_name.clone();

    let resize_size = use_state(|| None);
    let resize_size_clone = resize_size.clone();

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

        let window = window().unwrap();
        let document = window.document().unwrap();

        let input_file = Document::query_selector(&document, ".file_upload")
            .unwrap()
            .unwrap();

        input_file.set_inner_html(&value.name());

        let download_button = Document::query_selector(&document, ".download")
            .unwrap()
            .unwrap();

        download_button
            .set_attribute("download", &format!("mosaic_{}", &value.name()))
            .unwrap();

        let reader = FileReader::new().unwrap();

        reader.read_as_data_url(&value).unwrap();

        let function = Function::new_with_args(
            "reader",
            "document.querySelector('.base64_decoder').innerHTML = reader.currentTarget.result;",
        );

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

    let handle_resize_select = Callback::from(move |event: InputEvent| {
        let value = event
            .target()
            .unwrap()
            .unchecked_into::<HtmlInputElement>()
            .value();
        resize_size.set(Some(value));
    });

    let create_mosaic = {
        let dataset_name = dataset_name_clone.clone();
        let resize_size = resize_size_clone.clone();

        Callback::from(move |_| {
            let dataset_name = dataset_name.clone();
            let resize_size = resize_size.clone();

            wasm_bindgen_futures::spawn_local(async move {
                let start = Local::now();
                let window: Window = window().unwrap();
                let document = window.document().unwrap();

                Document::query_selector(&document, ".error")
                    .unwrap()
                    .unwrap()
                    .set_inner_html("");

                let output_img_div = Document::query_selector(&document, ".img")
                    .unwrap()
                    .unwrap();

                output_img_div.set_class_name("img loading");

                let loading_anim = Document::query_selector(&document, ".loading_anim")
                    .unwrap()
                    .unwrap();

                loading_anim.set_class_name("loading_anim");

                let input_img = Document::query_selector(&document, ".base64_decoder")
                    .unwrap()
                    .unwrap()
                    .inner_html();

                // clean input image base64
                let input_img: DynamicImage = match base64_to_img(&input_img) {
                    Some(img) => img,
                    None => return add_error(document),
                };

                // resize image
                let resize_size_int: u32 = resize_size
                    .as_ref()
                    .unwrap_or(&String::from("128"))
                    .parse()
                    .unwrap();
                let input_img_resized = resize_img(input_img, (resize_size_int, resize_size_int));

                let mut pixels: Vec<String> = Vec::new();
                let mut pixels_unique: Vec<String> = Vec::new();
                for y in 0..input_img_resized.dimensions().0 {
                    for x in 0..input_img_resized.dimensions().1 {
                        let pixel = input_img_resized.get_pixel(x, y);
                        let pixel_str = format!("{},{},{}", pixel[0], pixel[1], pixel[2]);
                        if !pixels.contains(&pixel_str) {
                            pixels_unique.push(pixel_str.clone());
                        }
                        pixels.push(pixel_str.clone());
                    }
                }

                let headers = Headers::new();
                headers.append("Content-Type", "application/x-www-form-urlencoded");

                let backend_url = &format!("http://localhost:4000/",);
                let dataset = Request::new(backend_url)
                    .method(Method::POST)
                    .headers(headers)
                    .body(format!(
                        "dataset={}&colors={}",
                        urlencoding::encode(
                            dataset_name.as_ref().unwrap_or(&String::from("emojis"))
                        ),
                        urlencoding::encode(pixels_unique.join("-").as_str())
                    ))
                    .send()
                    .await
                    .unwrap()
                    .text()
                    .await
                    .unwrap();

                let base64_imgs: Vec<&str> = dataset.split("\n").collect();

                // create empty image for mosaic
                let mut new_image =
                    RgbImage::new(resize_size_int * tile_size, resize_size_int * tile_size);

                // actual mosaic loop
                let mut index = 0;
                for y in 0..input_img_resized.dimensions().0 {
                    for x in 0..input_img_resized.dimensions().1 {
                        let tile_x = (x * tile_size) as i64;
                        let tile_y = (y * tile_size) as i64;

                        let pixel = &pixels[index];
                        let img_index = pixels_unique
                            .iter()
                            .position(|r| r == pixel.as_str())
                            .unwrap();

                        let tile_img_base64 = String::from(base64_imgs[img_index]);
                        let tile_img = match base64_to_img(&tile_img_base64) {
                            Some(img) => img.to_rgb8(),
                            None => return add_error(document),
                        };

                        image::imageops::overlay(&mut new_image, &tile_img, tile_x, tile_y);
                        index += 1;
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

                let time = format!("{}", (Local::now() - start).num_milliseconds());

                download_button.set_class_name("download");

                loading_anim.set_class_name("loading_anim hidden");
                Document::query_selector(&document, "div")
                    .unwrap()
                    .unwrap()
                    .set_inner_html(&time);
            });
        })
    };

    html! {
        <>
            <div></div>
            <div class="content">
                <p>{"Output image"}</p>
                <div class={"img"} style={format!("background-image: url({})", mosaic_output.as_str())}>
                    <div class="loading_anim hidden"></div>
                </div>
                <p class="error"></p>
                <a class="download hidden" download={"download.png"}>{"download image"}</a>
            </div>

            <div class="footer">
                // invisble part of footer
                <div class="base64_decoder" style="display: none;"></div>
                <div style="width: 0; height: 0; overflow: hidden;">
                    <input class="input_file" id="input_file" type="file" onchange={handle_file_input} accept="image/png, image/jpeg"/>
                </div>

                // content part of footer
                <div class="widget">
                    <p>{"Input image"}</p>
                    <label class="file_upload" for="input_file">{ "Upload file" }</label>
                </div>

                <div class="widget">
                    <p>{"Resize scale"}</p>
                    <select class="resize_select" oninput={handle_resize_select}>
                        // <option value="256">{"256x256 pixels"}</option>
                        <option value="128" selected=true>{"128x128 pixels"}</option>
                        <option value="64">{"64x64 pixels"}</option>
                    </select>
                </div>

                <div class="widget">
                    <p>{"Tile images"}</p>
                    <select class="dataset_select" oninput={handle_dataset_select}>
                        <option value="emojis" selected={true}>{"Emojis"}</option>
                        <option value="cats">{"Cats"}</option>
                    </select>
                </div>

                <button class="create" onclick={create_mosaic}>{ "Create mosaic" }</button>
            </div>
        </>
    }
}

fn add_error(document: Document) -> () {
    Document::query_selector(&document, ".error")
        .unwrap()
        .unwrap()
        .set_inner_html("Unkown error try a diffrent image or try again later");

    Document::query_selector(&document, ".loading_anim")
        .unwrap()
        .unwrap()
        .set_class_name("loading_anim hidden");

    Document::query_selector(&document, ".download")
        .unwrap()
        .unwrap()
        .set_class_name("download hidden");

    let img = Document::query_selector(&document, ".img")
        .unwrap()
        .unwrap();

    img.set_class_name("img");
    img.set_attribute("style", "background-image: none;")
        .unwrap();
}

fn main() {
    yew::Renderer::<App>::new().render();
}
