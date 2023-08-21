use crate::Page;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct SwitchPageProps {
    pub switch_page: Callback<u8>,
}

#[function_component(Header)]
pub fn header(props: &SwitchPageProps) -> Html {
    let switch_page = props.switch_page.clone();
    let page = use_state(|| Page::Create);
    let page_clone = page.clone();

    let handle_switch_page = Callback::from(move |_| {
        if *page == Page::Create {
            page.set(Page::Gallery);
        } else {
            page.set(Page::Create);
        }

        switch_page.emit(0);
    });
    html! {
        <div class="header">
            <div class="top_row">
            if *page_clone == Page::Create {
                <a class="switch_page" onclick={handle_switch_page}>{"Gallery"}</a>
            } else {
                <a class="switch_page" onclick={handle_switch_page}>{"Try creating one"}</a>
            }
                <h1>{"Make mosaic"}</h1>
            </div>
                <p>{"create a beautiful mosaic with any image"}</p>
        </div>
    }
}
