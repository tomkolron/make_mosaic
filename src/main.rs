use gloo_console::log;
use image::{imageops, DynamicImage, GenericImageView, RgbImage};
use reqwasm::http::{Method, Request};
use wasm_bindgen::JsCast;
use yew::prelude::*;

mod img_utils;
use img_utils::{base64_to_img, img_to_base64, resize_img};

use chrono::offset::Local;
use js_sys::Function;
use web_sys::{window, Document, FileReader, HtmlInputElement, Window};

const API_URL: &str = "/api";

#[function_component]
fn App() -> Html {
    let dataset_name = use_state(|| None);
    let dataset_name_clone = dataset_name.clone();

    let resize_size = use_state(|| None);
    let resize_size_clone = resize_size.clone();

    let quality = use_state(|| None);
    let quality_clone = quality.clone();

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

        let file_name = value.clone().name();
        let file_vec: Vec<&str> = file_name.split(".").collect();

        input_file.set_inner_html(&value.name());
        if &file_vec[file_vec.len() - 1] != &"jpg"
            && &file_vec[file_vec.len() - 1] != &"png"
            && &file_vec[file_vec.len() - 1] != &"jpeg"
        {
            Document::query_selector(&document, ".base64_decoder")
                .unwrap()
                .unwrap()
                .set_inner_html("");

            return specified_error(
                &document,
                String::from("File type not supported use .png, .jpg or .jpeg"),
            );
        } else {
            remove_errors(&document);
        }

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

    let handle_quality_select = Callback::from(move |event: InputEvent| {
        let window = window().unwrap();
        let document = window.document().unwrap();

        let label = Document::query_selector(&document, ".quality_wrapper > p")
            .unwrap()
            .unwrap();

        let value = event
            .target()
            .unwrap()
            .unchecked_into::<HtmlInputElement>()
            .value();

        label.set_inner_html(&format!("{}%", &value));
        quality.set(Some(value));
    });

    let create_mosaic = {
        let dataset_name = dataset_name_clone.clone();
        let resize_size = resize_size_clone.clone();
        let quality = quality_clone.clone();

        Callback::from(move |_| {
            let dataset_name = dataset_name.clone();
            let resize_size = resize_size.clone();
            let quality = quality.clone();

            wasm_bindgen_futures::spawn_local(async move {
                let start_time = Local::now();
                let window: Window = window().unwrap();
                let document = window.document().unwrap();

                let loading_anim = Document::query_selector(&document, ".loading_anim")
                    .unwrap()
                    .unwrap();

                loading_anim.set_class_name("loading_anim");

                Document::query_selector(&document, ".error")
                    .unwrap()
                    .unwrap()
                    .set_inner_html("");

                let output_img_div = Document::query_selector(&document, ".img")
                    .unwrap()
                    .unwrap();

                output_img_div.set_class_name("img loading");

                let input_img = Document::query_selector(&document, ".base64_decoder")
                    .unwrap()
                    .unwrap()
                    .inner_html();

                if input_img == "" {
                    return specified_error(&document, String::from("First upload a valid image"));
                }

                // clean input image base64
                let input_img: DynamicImage = match base64_to_img(&input_img) {
                    Some(img) => img,
                    None => return unkown_error(document),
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

                let req_data = format!(
                    "{}\n{}\n{}",
                    dataset_name.as_ref().unwrap_or(&String::from("emojis")),
                    quality.as_ref().unwrap_or(&String::from("50")),
                    pixels_unique.join("-")
                );

                let start_req_time = Local::now();
                let dataset = match Request::new(API_URL)
                    .method(Method::POST)
                    .body(req_data)
                    .send()
                    .await
                {
                    Ok(dataset) => dataset.text().await.unwrap(),
                    Err(_e) => {
                        specified_error(
                            &document,
                            String::from("Couldn't connect to api try later"),
                        );
                        return ();
                    }
                };

                let req_time = format!(
                    "Request time: {}",
                    (Local::now() - start_req_time).num_milliseconds()
                );

                let base64_imgs: Vec<&str> = dataset.split("\n").collect();

                // create empty image for mosaic
                let mut new_image =
                    RgbImage::new(resize_size_int * tile_size, resize_size_int * tile_size);

                // actual mosaic loop
                let mut index = 0;
                for y in 0..resize_size_int {
                    for x in 0..resize_size_int {
                        let tile_x = (x * tile_size) as i64;
                        let tile_y = (y * tile_size) as i64;

                        let pixel = &pixels[index];
                        let img_index = pixels_unique
                            .iter()
                            .position(|r| r == pixel.as_str())
                            .unwrap();

                        let tile_img = match base64_to_img(base64_imgs[img_index]) {
                            Some(img) => img.to_rgb8(),
                            None => return unkown_error(document),
                        };

                        imageops::overlay(&mut new_image, &tile_img, tile_x, tile_y);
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

                let time = format!(
                    "Create time: {}",
                    (Local::now() - start_time).num_milliseconds()
                );

                download_button.set_class_name("download");

                loading_anim.set_class_name("loading_anim hidden");
                Document::query_selector(&document, ".time")
                    .unwrap()
                    .unwrap()
                    .set_inner_html(&time);

                Document::query_selector(&document, ".req_time")
                    .unwrap()
                    .unwrap()
                    .set_inner_html(&req_time);
            });
        })
    };

    html! {
        <>
            <div class="header">
              <h1>{"Make mosaic"}</h1>
            </div>
            <div class="time"></div>
            <div class="req_time"></div>
            <div class="page">
                <div class="content">
                    <p>{"Output image"}</p>
                    <div class={"img"} >
                        <div class="loading_anim hidden"></div>
                    </div>
                    <p class="error"></p>
                    <a class="download hidden" download={"download.png"}>{"Download image"}</a>
                </div>

                <div class="footer">
                    // invisble part of footer
                    <div class="base64_decoder" style="display: none;"></div>
                    <div style="width: 0; height: 0; overflow: hidden;">
                        <input class="input_file" id="input_file" type="file" onchange={handle_file_input}/>
                    </div>

                    // content part of footer
                    <div class="widget">
                        <p>{"Input image"}</p>
                        <label class="file_upload" for="input_file" accept="image/jpeg image/png" >{ "Upload file" }</label>
                    </div>

                    <div class="widget">
                        <p>{"Quality"}</p>
                        <div class="quality_wrapper">
                            <p>{"50%"}</p>
                            <input class="quality" oninput={handle_quality_select} min="1" max="100" type="range"/>
                        </div>
                    </div>

                    <div class="widget">
                        <p>{"Resize scale"}</p>
                        <select class="resize_select" oninput={handle_resize_select}>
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
            </div>
            <div class="links">
                <div>
                    {"Author:"}
                    <a href="https://gitlab.com/Tomkolron">{"tomkolron"}</a>
                </div>
                <div>
                    {"Built with:"}
                    <a href="https://yew.rs/">{"yew"}</a>
                    {","}
                    <a href="https://rocket.rs/">{"rocket"}</a>
                    {","}
                    <a href="https://github.com/image-rs/image">{"image"}</a>
                </div>
            </div>
        </>
    }
}

fn unkown_error(document: Document) -> () {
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

fn specified_error(document: &Document, error: String) -> () {
    Document::query_selector(&document, ".error")
        .unwrap()
        .unwrap()
        .set_inner_html(&error);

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

fn remove_errors(document: &Document) -> () {
    Document::query_selector(&document, ".error")
        .unwrap()
        .unwrap()
        .set_inner_html("");
}

fn main() {
    yew::Renderer::<App>::new().render();
}
