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
            <a class="gallery_img" href={format!("/gallery/{}", img.id)}>
                <div style={format!("background: url(/assets/gallery/{})", img.path.to_owned())}class="img">
                </div>
                <p class="title">{img.title.to_owned()}</p>
            </a>
            }
        }).collect::<Html>()
    }
        </div>
    }
}
