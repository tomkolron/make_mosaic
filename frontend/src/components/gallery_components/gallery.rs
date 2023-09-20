use crate::components::create_components::OutputImage;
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
                <div class="gallery_img panel">
                    <p class="title">{img.title.to_owned()}</p>
                    <a href={format!("/gallery/{}", img.id)}>
                        <OutputImage img={format!("/assets/gallery/{}",img.path)} small={true} />
                    </a>
                </div>
            }
        }).collect::<Html>()
    }
        </div>
    }
}
