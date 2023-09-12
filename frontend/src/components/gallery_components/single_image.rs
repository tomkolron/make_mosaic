use crate::Image;
use web_sys::{window, Document, Window};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SingleImageProps {
    pub images: Vec<Image>,
    pub id: String,
}

#[function_component(SingleImage)]
pub fn single_image(props: &SingleImageProps) -> Html {
    let images = props.images.clone();
    let image = match images.len() {
        0 => None,
        _ => Some(
            images
                .iter()
                .filter(|img| img.id.to_string() == props.id)
                .collect::<Vec<&Image>>()[0],
        ),
    };

    let is_fullscreen = use_state(|| false);

    let fullscreen_handle = Callback::from(move |_| {
        let window: Window = window().unwrap();
        let document = window.document().unwrap();
        let img = Document::query_selector(&document, ".img.large")
            .unwrap()
            .unwrap();
        let mask = Document::query_selector(&document, ".mask")
            .unwrap()
            .unwrap();

        let body = Document::query_selector(&document, "body")
            .unwrap()
            .unwrap();

        let screen_size = (body.client_width(), body.client_height());
        if !*is_fullscreen {
            match screen_size {
                s if s.0 > s.1 => {
                    mask.set_class_name("mask fullscreen h");
                    img.set_class_name("img large fullscreen h");
                }
                s if s.0 < s.1 => {
                    mask.set_class_name("mask fullscreen v");
                    img.set_class_name("img large fullscreen v");
                }
                _ => {
                    mask.set_class_name("mask fullscreen");
                    img.set_class_name("img large fullscreen");
                }
            };
            is_fullscreen.set(true);
        } else {
            img.set_class_name("img large loaded");
            mask.set_class_name("mask");

            is_fullscreen.set(false);
        }
    });

    html! {
    <div class="body">
    if image.is_none() {
        <div class="img_container panel">
            <div class="img large loading">
            </div>
        </div>
    }else {
        <div class="img_container panel">
            <p class="title">{image.unwrap().title.to_owned()}</p>
            <div class="mask"></div>
            <div style={format!("background: url(/assets/gallery/{})", image.unwrap().path)} class="img large loaded" onclick={fullscreen_handle}>
            </div>
        </div>
    }
    </div>
    }
}
