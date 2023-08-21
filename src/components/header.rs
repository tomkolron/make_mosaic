use crate::components::SwitchPage;
use yew::prelude::*;

#[function_component(Header)]
pub fn header() -> Html {
    html! {
        <div class="header">
            <div class="top_row">
                <SwitchPage/>
                <h1>{"Make mosaic"}</h1>
            </div>
                <p>{"create a beautiful mosaic with any image"}</p>
        </div>
    }
}
