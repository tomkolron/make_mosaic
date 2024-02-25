use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ResizeProps {
    pub resize_select: Callback<String>,
}

#[function_component(ResizeSelect)]
pub fn resize_select(props: &ResizeProps) -> Html {
    let resize_select_clone = props.resize_select.clone();

    let handle_resize_select = Callback::from(move |event: InputEvent| {
        let value = event
            .target()
            .unwrap()
            .unchecked_into::<HtmlInputElement>()
            .value();
        resize_select_clone.emit(value);
    });

    html! {
        <div class="widget">
            <p>{"Resize scale"}</p>
            <select class="basic_button resize_select" oninput={handle_resize_select}>
                <option value="256">{"256x256 pixels"}</option>
                <option value="128" selected=true>{"128x128 pixels"}</option>
                <option value="64">{"64x64 pixels"}</option>
            </select>
        </div>
    }
}
