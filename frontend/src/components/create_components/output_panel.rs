use crate::components::create_components::PublishPanel;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct OutputPanelProps {
    pub children: Children,
}

#[function_component(OutputPanel)]
pub fn output_panel(props: &OutputPanelProps) -> Html {
    let publish_popup = use_state(|| false);
    let publish_popup_clone = publish_popup.clone();

    let publish = move |_| {
        publish_popup.set(true);
    };

    html! {
        <>
            <div class="output panel">
                {props.children.clone()}
                <div class="output_container">
                    <p class="error"></p>
                    <div class="time"></div>
                    <a class="basic_button download hidden" download={"download.png"}>{"Download image"}</a>
                    <a class="basic_button publish" onclick={publish}>{"publish"}</a>
                </div>
            </div>
        if *publish_popup_clone {
            <PublishPanel/>
        }
        </>
    }
}
