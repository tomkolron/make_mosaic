use crate::Image;
use gloo_console::log;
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
            <div class="gallery_img panel">
                <p class="title">{img.title.to_owned()}</p>
                <a class="img" style={format!("background: url(assets/gallery/{})", img.path.to_owned())} href={format!("/gallery/{}", img.id)}>
                </a>
                // <div class="info_panel">
                    //<div class="likes">
                        //<i class="fa-regular fa-heart"></i>
                        //<p>{img.likes}</p>
                    //</div>
                // </div>
            </div>
            }
        }).collect::<Html>()
    }
        </div>
    }
}
