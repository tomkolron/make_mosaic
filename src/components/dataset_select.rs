use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct DatasetProps {
    pub dataset_select: Callback<String>,
}

#[function_component(DatasetSelect)]
pub fn dataset_select(props: &DatasetProps) -> Html {
    let dataset_select_clone = props.dataset_select.clone();

    let handle_dataset_select = Callback::from(move |event: InputEvent| {
        let value = event
            .target()
            .unwrap()
            .unchecked_into::<HtmlInputElement>()
            .value();
        dataset_select_clone.emit(value);
    });

    html! {
        <div class="widget">
            <p>{"Tile images"}</p>
            <select class="dataset_select" oninput={handle_dataset_select}>
                <option value="emojis" selected={true}>{"Emojis"}</option>
                <option value="cats">{"Cats"}</option>
                <option value="birds">{"Birds"}</option>
            </select>
        </div>
    }
}
