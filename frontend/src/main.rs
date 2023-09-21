use yew_router::prelude::*;

mod components;
use components::{CreatePage, GalleryPage, GalleryPageProps, NotFoundPage};

mod img_utils;

mod errors;
use yew::{function_component, html, Html};

#[derive(Clone, Routable, PartialEq, Debug)]
pub enum Route {
    #[at("/")]
    Create,
    #[at("/gallery")]
    Gallery,
    #[at("/gallery/:id")]
    GalleryPage { id: String },
    #[not_found]
    #[at("/404")]
    NotFound,
}

fn switch(routes: Route) -> Html {
    match routes {
        Route::Create => html! { <CreatePage /> },
        Route::Gallery => html! { <GalleryPage /> },
        Route::GalleryPage { id } => {
            let id = GalleryPageProps { id: Some(id) };
            html! {
                <GalleryPage ..id />
            }
        }
        Route::NotFound => html! { <NotFoundPage /> },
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
