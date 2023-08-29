use crate::components::gallery_components::*;
use crate::components::*;
use yew::prelude::*;

#[function_component(GalleryPage)]
pub fn gallery_page() -> Html {
    html! {
    <>
    <Header/>
    <Gallery/>
    <Footer/>
    </>
    }
}
