use reqwasm::http::{Method, Request};
use yew::prelude::*;

mod components;
use components::{
    ControlPanel, CreateMosiac, DatasetSelect, FileInput, Footer, Header, MosaicProps, OutputImage,
    OutputPanel, ResizeSelect,
};

mod img_utils;

mod errors;
use yew::{function_component, html, Callback, Html};

#[function_component]
fn App() -> Html {
    let dataset = use_state(|| String::from(""));
    let dataset_clone = dataset.clone();

    let resize_size = use_state(|| String::from("128"));
    let resize_size_clone = resize_size.clone();

    let tile_size: u32 = 16;

    let dataset = Callback::from(move |value: String| {
        dataset.set(value);
    });

    let resize_select = Callback::from(move |value: String| resize_size.set(value));

    let create_mosaic = MosaicProps {
        resize_size: resize_size_clone.to_string(),
        dataset: dataset_clone.to_string(),
        tile_size,
    };

    html! {
        <>
            <Header />
            <div class="body">
                <OutputPanel>
                    <OutputImage />
                </OutputPanel>

                <ControlPanel>
                    // content part of footer
                    <FileInput />

                    // selection for resize scale of image
                    <ResizeSelect {resize_select} />

                    // selection for dataset to use (aka tile images)
                    <DatasetSelect {dataset} />

                    // button to create the acutal mosaic
                    <CreateMosiac ..create_mosaic />
                </ControlPanel>
            </div>
            <Footer />
        </>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
