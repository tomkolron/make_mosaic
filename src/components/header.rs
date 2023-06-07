use yew::prelude::*;

#[function_component(Header)]
pub fn header() -> Html {
    html! {
        <div class="header">
          <h1>{"Make mosaic"}</h1>
          <p>{"create a beautiful mosaic with any image"}</p>
        </div>
    }
}
