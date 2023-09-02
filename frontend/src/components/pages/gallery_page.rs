use crate::components::gallery_components::{Gallery, GalleryProps, SingleImage, SingleImageProps};
use crate::components::*;
use crate::Image;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct GalleryPageProps {
    pub id: Option<String>,
}

#[function_component(GalleryPage)]
pub fn gallery_page(props: &GalleryPageProps) -> Html {
    let images = vec![
        Image {
            id: 0,
            path: "0.jpg".to_string(),
            title: "Cute Dog".to_string(),
        },
        Image {
            id: 1,
            path: "1.jpg".to_string(),
            title: "Ginger Cat".to_string(),
        },
        Image {
            id: 2,
            path: "2.jpg".to_string(),
            title: "Birds".to_string(),
        },
        Image {
            id: 3,
            path: "3.jpg".to_string(),
            title: "Ginger cat small".to_string(),
        },
        Image {
            id: 4,
            path: "4.jpg".to_string(),
            title: "Birds small".to_string(),
        },
    ];

    let id = props.id.clone();
    html! {
    <>
    <Header/>
    if id.is_none() {
        <Gallery ..GalleryProps { images } />
    }else {
        <SingleImage ..SingleImageProps{ images, id: id.unwrap() }/>
    }
    <Footer/>
    </>
    }
}
