use yew::prelude::*;

mod components;
use components::{CreateMosiac, DatasetSelect, FileInput, Footer, OutputImage, ResizeSelect};

mod img_utils;

mod errors;

use yew::{function_component, html, Callback, Html, Properties};

#[derive(Properties, PartialEq)]
pub struct ResizeProps {
    pub resize_select: Callback<String>,
}

#[derive(Properties, PartialEq)]
pub struct DatasetProps {
    pub dataset_select: Callback<String>,
}

#[derive(Properties, PartialEq)]
pub struct MosaicProps {
    pub resize_size: String,
    pub dataset_name: String,
    pub tile_size: u32,
}

#[function_component]
fn App() -> Html {
    let dataset_name = use_state(|| String::from("emojis"));
    let dataset_name_clone = dataset_name.clone();

    let resize_size = use_state(|| String::from("128"));
    let resize_size_clone = resize_size.clone();

    let tile_size: u32 = 16;

    let dataset_select = Callback::from(move |value: String| dataset_name.set(value));

    let resize_select = Callback::from(move |value: String| resize_size.set(value));

    let create_mosaic = MosaicProps {
        resize_size: resize_size_clone.to_string(),
        dataset_name: dataset_name_clone.to_string(),
        tile_size,
    };

    html! {
        <>
            <div class="header">
              <h1>{"Make mosaic"}</h1>
              <p>{"create a beautiful mosaic with any image"}</p>
            </div>
            <div class="time"></div>
            <div class="req_time"></div>
            <div class="body">
                <div class="output panel">
                    <OutputImage />
                    <p class="error"></p>
                    <a class="download hidden" download={"download.png"}>{"Download image"}</a>
                </div>

                <div class="control panel">
                    // content part of footer
                    <FileInput />

                    // selection for resize scale of image
                    <ResizeSelect {resize_select} />

                    // selection for dataset to use (aka tile images)
                    <DatasetSelect {dataset_select} />

                    // button to create the acutal mosaic
                    <CreateMosiac ..create_mosaic />
                </div>
            </div>
            <Footer />
        </>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
