use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct DatasetProps {
    pub dataset_name: Callback<String>,
}

#[function_component(DatasetSelect)]
pub fn dataset_select(props: &DatasetProps) -> Html {
    let dataset_name = props.dataset_name.clone();

    let handle_dataset_select = Callback::from(move |event: InputEvent| {
        let dataset_name = dataset_name.clone();

        wasm_bindgen_futures::spawn_local(async move {
            let dataset_name_value = event
                .target()
                .unwrap()
                .unchecked_into::<HtmlInputElement>()
                .value();

            dataset_name.emit(dataset_name_value);
        });
    });

    html! {
        <div class="widget">
            <p>{"Tile images"}</p>
            <select class="dataset_select" oninput={handle_dataset_select}>
                <option value="" selected={true}>{"select"}</option>
                <option value="emojis">{"Emojis"}</option>
                <option value="cats">{"Cats"}</option>
                <option value="birds">{"Birds"}</option>
            </select>
        </div>
    }
}
