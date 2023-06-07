use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ControlPanelProps {
    pub children: Children,
}

#[function_component(ControlPanel)]
pub fn output_panel(props: &ControlPanelProps) -> Html {
    html! {
        <div class="control panel">
            {props.children.clone()}
        </div>
    }
}
