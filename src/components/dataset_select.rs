use crate::components::set_img_loading;
use crate::errors::specified_error;
use gloo_console::log;
use reqwasm::http::{Method, Request};
use wasm_bindgen::JsCast;
use web_sys::{window, HtmlInputElement, Window};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct DatasetProps {
    pub dataset: Callback<String>,
}

#[function_component(DatasetSelect)]
pub fn dataset_select(props: &DatasetProps) -> Html {
    let dataset = props.dataset.clone();

    let handle_dataset_select = Callback::from(move |event: InputEvent| {
        let dataset = dataset.clone();

        wasm_bindgen_futures::spawn_local(async move {
            let dataset_name = event
                .target()
                .unwrap()
                .unchecked_into::<HtmlInputElement>()
                .value();

            let window: Window = window().unwrap();
            let document = window.document().unwrap();

            set_img_loading(&document, true);

            set_img_loading(&document, false);
            let dataset_req = match Request::new("/api/get_all")
                .method(Method::POST)
                .body(dataset_name.to_string())
                .send()
                .await
            {
                Ok(dataset) => dataset.text().await.unwrap(),
                Err(_e) => {
                    specified_error(&document, String::from("Couldn't connect to api try later"));
                    return;
                }
            };
            dataset.emit(dataset_req);
        });
    });

    html! {
        <div class="widget">
            <p>{"Tile images"}</p>
            <select class="dataset_select" oninput={handle_dataset_select}>
                <option value="" selected={true}>{"select"}</option>
                <option value="emojis">{"Emojis"}</option>
                <option value="cats">{"Cats"}</option>
                <option value="birds">{"Birds"}</option>
            </select>
        </div>
    }
}
