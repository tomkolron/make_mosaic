use gloo_console::log;
use reqwasm::http::{Method, Request};
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
use web_sys::{window, Document, Window};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct PublishPanelProps {
    pub publish: Callback<String>,
}

#[function_component(PublishPanel)]
pub fn publish_page(props: &PublishPanelProps) -> Html {
    let publish_props = props.publish.clone();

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
    //
    // let mut img = String::from("");
    // let window: Window = window().unwrap();
    // let document = window.document().unwrap();
    //
    // // let download_button = Document::query_selector(&document, ".download")
    // //     .unwrap()
    // //     .unwrap();
    // // if !download_button.class_name().contains("hidden") {
    // //     img = download_button
    // //         .get_attribute("href")
    // //         .unwrap()
    // //         .replace("data:image/png;base64,", "")
    // //         .replace("data:image/jpeg;base64,", "");
    // // }

    let publish = Callback::from(move |_| {
        publish_props.emit((*title_clone).clone());
        // let img = img.clone();
        // let title = title_clone.clone();
        // let document = document.clone();
        // wasm_bindgen_futures::spawn_local(async move {
        //     let headers = reqwasm::http::Headers::new();
        //     headers.append("Content-Type", "application/json");
        //     let data = Request::new("/api/upload")
        //         .headers(headers)
        //         .method(Method::POST)
        //         .body(format!(
        //             "{{ \"title\": \"{}\", \"base64\": \"{}\"}}",
        //             *title, img
        //         ))
        //         .send()
        //         .await;
        //     if data.is_ok() {
        //         gloo_console::log!("done uploading");
        //         Document::query_selector(&document, ".done")
        //             .unwrap()
        //             .unwrap()
        //             .set_class_name("done");
        //     }
        // });
    });

    html! {
        <div class="publish_panel">
            <p>{"Publish your image"}</p>
            <p>{"Title:"}</p>
            <input oninput={title_input} type="text"/>
            <button class="basic_button" onclick={publish}>{"Publish"}</button>
            <p class="done hidden">{"Done!"}</p>
        </div>
    }
}
