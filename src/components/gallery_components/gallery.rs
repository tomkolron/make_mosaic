use crate::Image;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct GalleryProps {
    pub images: Vec<Image>,
}

#[function_component(Gallery)]
pub fn gallery(props: &GalleryProps) -> Html {
    let images = props.images.clone();

    html! {
        <div class="gallery">
    {
        images.iter().map(|img| {
            html!{
            <div class="gallery_img">
                <a style={format!("background: url(/assets/gallery/{})", img.path.to_owned())} href={format!("/gallery/{}", img.id)} class="img">
                </a>
                <a href={format!("/gallery/{}", img.id)} class="title">{img.title.to_owned()}</a>
            </div>
            }
        }).collect::<Html>()
    }
        </div>
    }
}
