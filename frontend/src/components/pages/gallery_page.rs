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
    let images = use_state(|| vec![]);
    {
        let images = images.clone();
        use_effect_with_deps(
            move |_| {
                let images = images.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let json = Request::new("/api/")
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

    //     let images = vec![
    // Image {
    //         id: 0,
    //         path: "0.jpg".to_string(),
    //         title: "Cute Dog".to_string(),
    //         likes: 5,
    //     },
    //     Image {
    //         id: 1,
    //         path: "1.jpg".to_string(),
    //         title: "Ginger Cat".to_string(),
    //         likes: 2,
    //     },
    //     Image {
    //         id: 2,
    //         path: "2.jpg".to_string(),
    //         title: "Birds".to_string(),
    //         likes: 20,
    //     },
    //     Image {
    //         id: 3,
    //         path: "3.jpg".to_string(),
    //         title: "Ginger cat small".to_string(),
    //         likes: 453,
    //     },
    //     Image {
    //         id: 4,
    //         path: "4.jpg".to_string(),
    //         title: "Birds small".to_string(),
    //         likes: 124,
    //     },
    // ];
    let id = props.id.clone();

    // let image = images
    //     .iter()
    //     .filter(|img| img.id == id)
    //     .collect::<Vec<Image>>();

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
