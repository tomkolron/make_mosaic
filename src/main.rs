use gloo_console::log;
use image::{DynamicImage, GenericImageView, RgbImage};
use reqwasm::http::Request;
use web_sys::console::log;
use yew::prelude::*;
mod img_utils;
use img_utils::{base64_to_img, get_wanted_color, img_to_base64};
// use web_sys::{Blob, EventListener, File, FileList, FileReader, HtmlInputElement};

#[function_component]
fn App() -> Html {
    let base64_str = use_state(|| String::from(""));
    let tile_size: u32 = 16;

    let data_set_name = "emojis";
    let input_img_file = "tupac_64";

    let test_time = {
        let base64_str = base64_str.clone();
        Callback::from(move |_| {
            let base64_str = base64_str.clone();

            wasm_bindgen_futures::spawn_local(async move {
                // get data set of images (tiles in the mosaic)
                let data_set_url = &format!("imgs/{}/base64.txt", data_set_name);
                let data_set = Request::get(data_set_url)
                    .send()
                    .await
                    .unwrap()
                    .text()
                    .await
                    .unwrap();

                // get list of avrage color of each image
                let avg_color_url = &format!("imgs/{}/avg_colors.txt", data_set_name);
                let avg_colors = Request::get(avg_color_url)
                    .send()
                    .await
                    .unwrap()
                    .text()
                    .await
                    .unwrap();

                // get input image
                let input_img_url = &format!("imgs/inputs/{}.txt", input_img_file);
                let input_img = Request::get(input_img_url)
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
                let input_img = base64_to_img(&input_img.replace("\n", ""));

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
                        let tile_img = base64_to_img(&tile_img_base64).to_rgb8();

                        image::imageops::overlay(&mut new_image, &tile_img, tile_x, tile_y);
                    }
                }
                // convert mosiac into dynamic image
                let new_image_dynamic: DynamicImage = new_image.try_into().unwrap();

                // convert the dynamic image into base64
                let new_image_base64 = img_to_base64(new_image_dynamic);

                // set the base64 that will be displayed
                base64_str.set(new_image_base64);
            });
        })
    };

    // let file_reader = {
    //     move |file: Event| {
    //         let reader = FileReader::new().unwrap();
    //         let target = file.target().unwrap();
    //         let file = target
    //             .unchecked_into::<HtmlInputElement>()
    //             .files()
    //             .unwrap()
    //             .item(0);
    //
    //         let function = Function::new_with_args(
    //             "reader",
    //             "setTimeout(function() {console.log(reader.onload)}, 2000);",
    //         );
    //         reader.set_onload(Some(&function));
    //
    //         reader
    //             .read_as_data_url(&file.unwrap().try_into().unwrap())
    //             .unwrap();
    //     }
    // };

    html! {
        <div>
            <button onclick={test_time}>{ "test mosaic" }</button>
            <img src={format!("{}", base64_str.as_str())}/>
            // <input type="file" onchange={file_reader}/>
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
