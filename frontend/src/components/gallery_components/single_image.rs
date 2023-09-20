use crate::components::create_components::OutputImage;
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

    html! {
    <div class="body">
    if image.is_none() {
        <div class="img_container panel">
            <div class="img large loading"></div>
        </div>
    }else {
        <div class="img_container panel">
            <p class="title">{image.unwrap().title.to_owned()}</p>
            <OutputImage img={format!("/assets/gallery/{}",image.unwrap().path.to_owned())} />
        </div>
    }
    </div>
    }
}
