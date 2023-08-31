use crate::Page;
use web_sys::window;
use yew::prelude::*;

#[function_component(Header)]
pub fn header() -> Html {
    let current_page = match window().unwrap().location().pathname() {
        Ok(location) => {
            if location.contains("/gallery") {
                Page::Gallery
            } else {
                Page::Create
            }
        }
        Err(_) => Page::Create,
    };

    html! {
        <div class="header">
            <div class="top_row">
                if current_page == Page::Gallery {
                    <a class="switch_page" href="/" >{"Create"}</a>
                } else {
                    <a class="switch_page" href="/gallery" >{"Gallery"}</a>
                }
                <h1>{"Make mosaic"}</h1>
            </div>
                <p>{"create a beautiful mosaic with any image"}</p>
        </div>
    }
}
