use wasm_bindgen::JsCast;
use web_sys::{window, Document};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct OutputImageProps {
    pub img: Option<String>,
    pub small: Option<bool>,
}

#[function_component(OutputImage)]
pub fn output_image(props: &OutputImageProps) -> Html {
    let img = props.img.to_owned();
    let small = props.small;

    let handle_img_fullscreen = move |_| {
        let window = window().unwrap();
        let document = window.document().unwrap();
        if small.is_some() && small.unwrap() {
            return;
        }

        let img = Document::query_selector(&document, ".img.loaded").unwrap();
        if img.is_none() {
            return;
        }
        let img = img.unwrap();
        let mask = Document::query_selector(&document, ".mask")
            .unwrap()
            .unwrap();
        let body = Document::query_selector(&document, "body")
            .unwrap()
            .unwrap();

        let screen_size = (body.client_width(), body.client_height());
        if Document::query_selector(&document, ".fullscreen")
            .unwrap()
            .is_none()
        {
            match screen_size {
                s if s.0 > s.1 => {
                    mask.set_class_name("mask fullscreen h");
                    img.set_class_name("img loaded fullscreen h");
                }
                s if s.0 < s.1 => {
                    mask.set_class_name("mask fullscreen v");
                    img.set_class_name("img loaded fullscreen v");
                }
                _ => {
                    mask.set_class_name("mask fullscreen");
                    img.set_class_name("img loaded fullscreen");
                }
            }
            body.set_class_name("fullscreen");
        } else {
            mask.set_class_name("mask");
            img.set_class_name("img loaded");
            body.set_class_name("");
        }
    };

    let img_error = Callback::from(move |e: Event| {
        e.target()
            .unwrap()
            .unchecked_into::<web_sys::Element>()
            .set_attribute("style", "display: none;")
            .unwrap();
    });

    html! {
        <>
            <div class="mask"></div>
            if img.is_some() {
                <div class="img loaded" onclick={handle_img_fullscreen}>
                    <img src={img.unwrap()} onerror={img_error}/>
                </div>
            }else {
                <div class="img">
                </div>
            }
        </>
    }
}

pub fn set_img_loading(document: &Document, state: bool) {
    let loading_wrap = Document::query_selector(document, ".loading_anim")
        .unwrap()
        .unwrap();

    let output_img_div = Document::query_selector(document, ".img").unwrap().unwrap();
    if state {
        loading_wrap.set_class_name("loading_anim");
        output_img_div.set_class_name("img loading");
    } else {
        loading_wrap.set_class_name("loading_anim hidden");
        output_img_div.set_class_name("img");
    }
}
