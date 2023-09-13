use crate::components::gallery_components::{Gallery, GalleryProps, SingleImage, SingleImageProps};
use crate::components::*;
use crate::errors::specified_error;
use crate::Image;
use reqwasm::http::{Method, Request};
use web_sys::{window, Document, Window};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct GalleryPageProps {
    pub id: Option<String>,
}

async fn get_imgs() -> Result<Vec<Image>, Box<dyn std::error::Error>> {
    let json = Request::new("/api/imgs")
        .method(Method::GET)
        .send()
        .await?
        .text()
        .await?;
    let imgs = serde_json::from_str::<Vec<Image>>(&json)?;
    Ok(imgs)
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
                    let window: Window = window().unwrap();
                    let document = window.document().unwrap();
                    match get_imgs().await {
                        Ok(imgs) => {
                            images.set(imgs);
                        }
                        Err(_) => specified_error(&document, "Api error try later".to_string()),
                    };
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
    <p class="error"></p>
    <Footer/>
    </>
    }
}
