use crate::Image;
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

    html! {
    <div class="body">
        <h1>{image[0].title.to_owned()}</h1>
        <div style={format!("background: url(/assets/gallery/{})", image[0].path)} class="img large">
        </div>
    </div>
    }
}
