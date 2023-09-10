use crate::components::gallery_components::{Gallery, GalleryProps, SingleImage, SingleImageProps};
use crate::components::*;
use crate::Image;
use reqwasm::http::{Method, Request};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct GalleryPageProps {
    pub id: Option<String>,
}

#[function_component(GalleryPage)]
pub fn gallery_page(props: &GalleryPageProps) -> Html {
    let images = use_state(|| Vec::new());
    {
        let images = images.clone();
        use_effect_with_deps(
            move |_| {
                let images = images.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let json = Request::new("/api/imgs")
                        .method(Method::GET)
                        .send()
                        .await
                        .unwrap()
                        .text()
                        .await
                        .unwrap();
                    let images_a: Vec<Image> = serde_json::from_str(&json).unwrap();
                    images.set(images_a);
                });
            },
            (),
        )
    }
    let id = props.id.clone();

    html! {
    <>
    <Header/>
    if id.is_none() {
        <Gallery ..GalleryProps { images: (*images).to_owned() } />
    }else {
        <SingleImage ..SingleImageProps{ images: (*images).clone(), id: id.unwrap() }/>
    }
    <Footer/>
    </>
    }
}
