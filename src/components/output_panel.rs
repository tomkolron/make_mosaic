use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct OutputPanelProps {
    pub children: Children,
}

#[function_component(OutputPanel)]
pub fn output_panel(props: &OutputPanelProps) -> Html {
    html! {
        <div class="output panel">
            {props.children.clone()}
            <div class="output_container">
            <p class="error"></p>
            <div class="time"></div>
            <a class="download hidden" download={"download.png"}>{"Download image"}</a>
            </div>
        </div>
    }
}
