use crate::components::create_components::{OutputImage, PublishPanel};
use reqwasm::http::{Method, Request};
use web_sys::{window, Document, Window};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct OutputPanelProps {
    pub output_img: Option<String>,
}

#[function_component(OutputPanel)]
pub fn output_panel(props: &OutputPanelProps) -> Html {
    let publish_popup = use_state(|| false);
    let publish_popup_clone = publish_popup.clone();
    let publish_popup_clone_clone = publish_popup_clone.clone();

    let publish_popup_open = move |_| {
        publish_popup.set(true);
    };

    let publish = move |title: String| {
        let window: Window = window().unwrap();
        let document = window.document().unwrap();

        let mut img = "".to_string();
        let download_button = Document::query_selector(&document, ".download")
            .unwrap()
            .unwrap();
        if !download_button.class_name().contains("hidden") {
            img = download_button
                .get_attribute("href")
                .unwrap()
                .replace("data:image/png;base64,", "")
                .replace("data:image/jpeg;base64,", "");
        }

        wasm_bindgen_futures::spawn_local(async move {
            let headers = reqwasm::http::Headers::new();
            headers.append("Content-Type", "application/json");
            let data = Request::new("/api/upload")
                .headers(headers)
                .method(Method::POST)
                .body(format!(
                    "{{ \"title\": \"{}\", \"base64\": \"{}\"}}",
                    title, img
                ))
                .send()
                .await;
            if data.is_ok() {
                gloo_console::log!("done uploading");
                Document::query_selector(&document, ".done")
                    .unwrap()
                    .unwrap()
                    .set_class_name("done");
            }
        });
        publish_popup_clone.set(false);
    };

    let output_img = props.output_img.clone();

    html! {
        <>
        if !*publish_popup_clone_clone {
            <div class="output panel">
                <OutputImage img={output_img.to_owned()} />
                <div class="output_container">
                    <p class="error"></p>
                    <div class="time"></div>
                    if output_img.is_some()  {
                        <a class="basic_button download" href={output_img.unwrap()} download={"download.png"}>{"Download image"}</a>
                        <a class="basic_button publish " onclick={publish_popup_open}>{"publish"}</a>
                    }
                </div>
            </div>
        }else {
            <PublishPanel {publish} />
        }
        </>
    }
}
