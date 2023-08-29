use crate::Page;
use gloo_console::log;
use web_sys::window;
use yew::prelude::*;
use yew_router::{navigator, prelude::*};

#[function_component(Header)]
pub fn header() -> Html {
    let current_page = match window().unwrap().location().pathname() {
        Ok(location) => {
            if location == "/" {
                Page::Create
            } else {
                Page::Gallery
            }
        }
        Err(_) => Page::Create,
    };

    html! {
        <div class="header">
            <div class="top_row">
                if current_page == Page::Create {
                    <a class="switch_page" href="/gallery" >{"Gallery"}</a>
                } else {
                    <a class="switch_page" href="/" >{"Create"}</a>
                }
                <h1>{"Make mosaic"}</h1>
            </div>
                <p>{"create a beautiful mosaic with any image"}</p>
        </div>
    }
}
