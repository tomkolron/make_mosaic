use crate::components::create_components::*;
use crate::components::*;
use crate::img_utils::base64_to_img;
use hex::decode;
use image::{ImageBuffer, Rgb};
use reqwasm::http::{Method, Request};
use yew::prelude::*;

#[function_component(CreatePage)]
pub fn create_page() -> Html {
    let dataset_name = use_state(|| String::from("emojis"));
    let dataset_name_clone = dataset_name.clone();

    let output_img: UseStateHandle<Option<String>> = use_state(|| None);
    let output_img_clone = output_img.clone();

    let publish_popup = use_state(|| false);
    let publish_popup_clone = publish_popup.clone();
    let publish_popup_clone_clone = publish_popup_clone.clone();

    let dataset = use_state(|| Dataset {
        colors: vec![],
        imgs: vec![],
    });
    {
        let dataset = dataset.clone();
        use_effect_with_deps(
            move |_| {
                let dataset = dataset.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let data = Request::new(&format!("/datasets/{}.txt", *dataset_name_clone))
                        .method(Method::GET)
                        .send()
                        .await
                        .unwrap()
                        .text()
                        .await
                        .unwrap();

                    let (colors, imgs): (Vec<[u8; 3]>, Vec<ImageBuffer<Rgb<u8>, Vec<u8>>>) = data
                        .split('\n')
                        .map(|line| {
                            let line_split = line.split('|').collect::<Vec<&str>>();
                            let hex = line_split[0];
                            let rgb = decode(hex).unwrap();
                            let color = [rgb[0], rgb[1], rgb[2]];
                            let img = base64_to_img(line_split[1]).unwrap();
                            (color, img)
                        })
                        .unzip();
                    dataset.set(Dataset { colors, imgs });
                });
            },
            (),
        )
    }

    let resize_size = use_state(|| String::from("128"));
    let resize_size_clone = resize_size.clone();

    let tile_size: u32 = 16;

    let dataset_name = Callback::from(move |value: String| {
        dataset_name.set(value);
    });

    let resize_select = Callback::from(move |value: String| resize_size.set(value));

    let img = Callback::from(move |value: String| {
        output_img.set(Some(value));
    });

    let create_mosaic = MosaicProps {
        resize_size: resize_size_clone.to_string(),
        dataset: (*dataset).clone(),
        tile_size,
        img,
    };

    let open_publish_popup = Callback::from(move |_| {
        publish_popup.set(true);
    });

    let close_publish_popup = Callback::from(move |_| {
        publish_popup_clone.set(false);
    });

    html! {
    <>
    <Header/>
    <div class="body">
        if !*publish_popup_clone_clone {

            <OutputPanel output_img={(*output_img_clone).to_owned()} open_publish_popup={open_publish_popup} />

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
        } else {
            <PublishPanel img={(*output_img_clone).to_owned()} close_popup={close_publish_popup.to_owned()} />
        }
    </div>
    <Footer />
    </>
    }
}
