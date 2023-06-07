use yew::prelude::*;

#[function_component(Footer)]
pub fn footer() -> Html {
    html! {
         <div class="links">
             <div>
                 {"Creator:"}
                 <a href="https://gitlab.com/Tomkolron">{"tomkolron"}</a>
             </div>
             <div>
                 {"Tools:"}
                 <a href="https://www.rust-lang.org/learn">{"rust"}</a>
                 {","}
                 <a href="https://yew.rs/">{"yew"}</a>
                 {","}
                 <a href="https://actix_web.rs/">{"actix"}</a>
            </div>
        </div>
    }
}
