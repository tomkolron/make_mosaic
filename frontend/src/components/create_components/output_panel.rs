use crate::components::DisplayImg;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct OutputPanelProps {
    pub output_img: Option<String>,
    pub output_time: f32,
    pub open_publish_popup: Callback<MouseEvent>,
}

#[function_component(OutputPanel)]
pub fn output_panel(props: &OutputPanelProps) -> Html {
    html! {
        <div class="output panel">
            <p>{"Output image"}</p>
            <DisplayImg img={props.output_img.to_owned()} />
            <div class="output_container">
                if props.output_img.is_some()  {
                    <div class="row">
                        <div class="time">{format!("time: {}s" ,props.output_time)}</div>
                        <a class="basic_button download" href={props.output_img.clone().unwrap()} download={"download.png"}>{"Download"}</a>
                        <a class="basic_button publish " onclick={props.open_publish_popup.clone()}>{"Publish"}</a>
                    </div>
                }
                <p class="error"></p>
            </div>
        </div>
    }
}
