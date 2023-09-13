use crate::components::create_components::OutputImage;
use crate::errors::{remove_errors, specified_error, unkown_error};
use reqwasm::http::{Method, Request};
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
use web_sys::{window, Document};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct PublishPanelProps {
    pub img: Option<String>,
    pub close_popup: Callback<()>,
}

#[function_component(PublishPanel)]
pub fn publish_page(props: &PublishPanelProps) -> Html {
    let img = props.img.clone();
    let img_clone = img.clone();

    let close_popup = props.close_popup.clone();
    let close_popup_clone = close_popup.clone();

    let title = use_state(|| "".to_string());
    let title_clone = title.clone();

    let title_input = move |event: InputEvent| {
        let title_data = event
            .target()
            .unwrap()
            .unchecked_into::<HtmlInputElement>()
            .value();
        title.set(title_data);
    };

    let publish = Callback::from(move |_| {
        let window = window().unwrap();
        let document = window.document().unwrap();

        let title = title_clone.clone();
        let close_popup = close_popup.clone();

        let img = match img_clone.clone() {
            Some(img) => img,
            None => {
                unkown_error(document);
                return;
            }
        };

        if !(*title).is_empty() {
            remove_errors(&document);
            wasm_bindgen_futures::spawn_local(async move {
                let headers = reqwasm::http::Headers::new();
                headers.append("Content-Type", "application/json");
                let data = Request::new("/api/upload")
                    .headers(headers)
                    .method(Method::POST)
                    .body(format!(
                        "{{ \"title\": \"{}\", \"base64\": \"{}\"}}",
                        *title, img
                    ))
                    .send()
                    .await;
                if data.is_ok() && data.unwrap().status() == 200 {
                    close_popup.emit(());
                } else {
                    specified_error(&document, "Api error try later".to_string());
                }
            });
        } else {
            specified_error(&document, "You need a title".to_string());
        }
    });

    let cancel = Callback::from(move |_| {
        close_popup_clone.emit(());
    });

    html! {
        <div class="publish panel">
            <p>{"Publish your image"}</p>
            <input oninput={title_input} placeholder="Title" type="text"/>
            if let Some(img) = img.clone() {
                <OutputImage {img} />
                <p class="error"></p>
            } else {
                <p class="error">{"Unkown error refresh page"}</p>
            }
            <div class="publish_buttons">
                <button class="basic_button" onclick={cancel}>{"Cancel"}</button>
                <button class="basic_button" onclick={publish}>{"Publish"}</button>
            </div>
        </div>
    }
}
