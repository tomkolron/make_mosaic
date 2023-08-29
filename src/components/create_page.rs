use crate::components::{
    ControlPanel, CreateMosiac, DatasetSelect, FileInput, Footer, Header, MosaicProps, OutputImage,
    OutputPanel, ResizeSelect,
};
use crate::Page;
use yew::prelude::*;

#[function_component(CreatePage)]
pub fn create_page() -> Html {
    let dataset_name = use_state(|| String::from("emojis"));
    let dataset_name_clone = dataset_name.clone();

    let resize_size = use_state(|| String::from("128"));
    let resize_size_clone = resize_size.clone();

    let tile_size: u32 = 16;

    let dataset_name = Callback::from(move |value: String| {
        dataset_name.set(value);
    });

    let resize_select = Callback::from(move |value: String| resize_size.set(value));
    // let switch_page = Callback::from(move |_| {
    //     if *current_page == Page::Create {
    //         current_page.set(Page::Gallery);
    //     } else {
    //         current_page.set(Page::Create);
    //     }
    //     // navigator.push(&Route::Gallery);
    // });

    let create_mosaic = MosaicProps {
        resize_size: resize_size_clone.to_string(),
        dataset_name: dataset_name_clone.to_string(),
        tile_size,
    };

    html! {
        <>
    <Header/>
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
            <DatasetSelect {dataset_name} />

            // button to create the acutal mosaic
            <CreateMosiac ..create_mosaic />
        </ControlPanel>
    </div>
    <Footer />
        </>
        }
}
