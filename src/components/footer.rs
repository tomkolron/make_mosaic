use yew::prelude::*;

#[function_component(Footer)]
pub fn footer() -> Html {
    html! {
         <div class="links">
             <div>
                 <div class="gitlab_logo"></div>
                 <a href="https://gitlab.com/Tomkolron" target="_blank">{"Gitlab"}</a>
             </div>
        </div>
    }
}
