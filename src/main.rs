use yew_router::prelude::*;

mod components;
use components::{CreatePage, GalleryPage};

mod img_utils;

mod errors;
use yew::{function_component, html, Html};

#[derive(PartialEq, Eq, Debug)]
pub enum Page {
    Create,
    Gallery,
}

#[derive(Clone, Routable, PartialEq, Debug)]
enum Route {
    #[at("/")]
    Create,
    #[at("/gallery")]
    Gallery,
}
fn switch(routes: Route) -> Html {
    match routes {
        Route::Create => html! { <CreatePage/> },
        Route::Gallery => html! { <GalleryPage/> },
    }
}
#[function_component]
fn App() -> Html {
    html! {
        <BrowserRouter>
            <Switch<Route> render={switch}/>
        </BrowserRouter>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}
