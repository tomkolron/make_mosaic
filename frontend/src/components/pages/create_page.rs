use crate::components::create_components::*;
use crate::components::*;
use crate::errors::specified_error;
use crate::img_utils::base64_to_img;
use hex::decode;
use oklab::{srgb_to_oklab, RGB};
use reqwasm::http::{Method, Request};
use web_sys::{window, Window};
use yew::prelude::*;

async fn get_dataset(dataset_name: String) -> Result<Dataset, Box<dyn std::error::Error>> {
    let data = Request::new(&format!("/datasets/{}.txt", dataset_name))
        .method(Method::GET)
        .send()
        .await?;
    Ok(data
        .text()
        .await?
        .split('\n')
        .filter_map(|line| {
            if line.is_empty() {
                return None;
            }
            let (hex, base64) = line.split_at(6);
            let rgb = decode(hex).unwrap();
            let color = srgb_to_oklab(RGB::new(rgb[0], rgb[1], rgb[2]));
            let color = [
                (color.l * 1000.) as i32,
                (color.a * 1000.) as i32,
                (color.b * 1000.) as i32,
            ];
            gloo_console::log!(format!("{:?}", color));

            let base64 = format!("iVBORw0KGgoAAAANSUhEUgAAABAAAAAQ{}", base64);
            let img = base64_to_img(base64.as_str()).unwrap();
            Some((color, img))
        })
        .collect::<Dataset>())
}

#[function_component(CreatePage)]
pub fn create_page() -> Html {
    let output_img: UseStateHandle<Option<String>> = use_state(|| None);
    let output_img_clone = output_img.clone();

    let output_time: UseStateHandle<f32> = use_state(|| 0.);
    let output_time_clone = output_time.clone();

    let publish_popup = use_state(|| false);
    let publish_popup_clone = publish_popup.clone();
    let publish_popup_clone_clone = publish_popup_clone.clone();

    let dataset: UseStateHandle<Dataset> = use_state(Dataset::new);
    let dataset_clone = dataset.clone();

    let window: Window = window().unwrap();
    let document = window.document().unwrap();
    {
        let dataset = dataset.clone();
        let document = document.clone();
        use_effect_with_deps(
            move |_| {
                let dataset = dataset.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let data = match get_dataset("emojis".to_string()).await {
                        Ok(data) => data,
                        Err(_) => {
                            return specified_error(&document, "Api error try later".to_string());
                        }
                    };
                    dataset.set(data);
                });
            },
            (),
        )
    }

    let resize_size = use_state(|| String::from("128"));
    let resize_size_clone = resize_size.clone();

    let tile_size: u32 = 16;

    let dataset_name = Callback::from(move |value: String| {
        let dataset = dataset.clone();
        let document = document.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let data = match get_dataset(value.to_string()).await {
                Ok(data) => data,
                Err(_) => {
                    return specified_error(&document, "Api error try later".to_string());
                }
            };
            dataset.set(data);
        });
    });

    let resize_select = Callback::from(move |value: String| resize_size.set(value));

    let output_img_handler = Callback::from(move |value: String| {
        output_img.set(Some(value));
    });

    let output_time_handler = Callback::from(move |value: f32| {
        output_time.set(value);
    });

    let create_mosaic = MosaicProps {
        resize_size: resize_size_clone.to_string(),
        dataset: (*dataset_clone).clone(),
        tile_size,
        output_img_handler,
        output_time_handler,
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

            <OutputPanel output_img={(*output_img_clone).to_owned()} output_time={(*output_time_clone).to_owned()} open_publish_popup={open_publish_popup} />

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
