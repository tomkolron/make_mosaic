use crate::components::{Footer, Gallery, Header};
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
