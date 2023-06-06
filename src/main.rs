use yew::prelude::*;

mod components;
use components::{
    create_mosaic::CreateMosiac, dataset_select::DatasetSelect, file_input::FileInput,
    output_image::OutputImage, resize_select::ResizeSelect,
};

mod img_utils;

mod errors;
mod set_img_loading;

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
            <div class="page">
                <div class="content">
                    <OutputImage />
                    <p class="error"></p>
                    <a class="download hidden" download={"download.png"}>{"Download image"}</a>
                </div>

                <div class="footer">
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
            // <div class="links">
            //     <div>
            //         {"Creator:"}
            //         <a href="https://gitlab.com/Tomkolron">{"tomkolron"}</a>
            //     </div>
            //     <div>
            //         {"Tools:"}
            //         <a href="https://www.rust-lang.org/learn">{"rust"}</a>
            //         {","}
            //         <a href="https://yew.rs/">{"yew"}</a>
            //         {","}
            //         <a href="https://actix_web.rs/">{"actix"}</a>
            //     </div>
            // </div>
        </>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
