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
    let image = images
        .iter()
        .filter(|img| img.id.to_string() == props.id)
        .collect::<Vec<&Image>>();

    let is_fullscreen = use_state(|| false);

    let fullscreen_handle = Callback::from(move |_| {
        let window: Window = window().unwrap();
        let document = window.document().unwrap();

        if !*is_fullscreen {
            Document::query_selector(&document, ".img.large")
                .unwrap()
                .unwrap()
                .set_class_name("img large fullscreen");

            Document::query_selector(&document, ".mask")
                .unwrap()
                .unwrap()
                .set_class_name("mask fullscreen");

            is_fullscreen.set(true);
        } else {
            Document::query_selector(&document, ".img.large")
                .unwrap()
                .unwrap()
                .set_class_name("img large");

            Document::query_selector(&document, ".mask")
                .unwrap()
                .unwrap()
                .set_class_name("mask");

            is_fullscreen.set(false);
        }
    });

    html! {
    <div class="body">
    <div class="img_container">
        <div class="mask"></div>
        <div style={format!("background: url(/assets/gallery/{})", image[0].path)} class="img large" onclick={fullscreen_handle}>
        </div>
        <p class="title">{image[0].title.to_owned()}</p>
    </div>
    </div>
    }
}
