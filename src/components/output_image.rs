use web_sys::{window, Document};
use yew::prelude::*;

#[function_component(OutputImage)]
pub fn output_image() -> Html {
    let handle_img_fullscreen = move |_| {
        let window = window().unwrap();
        let document = window.document().unwrap();
        let img = Document::query_selector(&document, ".img")
            .unwrap()
            .unwrap();
        let content = Document::query_selector(&document, ".content")
            .unwrap()
            .unwrap();
        let body = Document::query_selector(&document, "body")
            .unwrap()
            .unwrap();

        if img.get_attribute("style").unwrap() != "" {
            let screen_size = (body.client_width(), body.client_height());
            if Document::query_selector(&document, ".fullscreen")
                .unwrap()
                .is_none()
            {
                match screen_size {
                    s if s.0 > s.1 => {
                        content.set_class_name("content fullscreen h");
                    }
                    s if s.0 < s.1 => {
                        content.set_class_name("content fullscreen v");
                    }
                    _ => {
                        content.set_class_name("content fullscreen");
                    }
                }
                body.set_class_name("fullscreen");
            } else {
                content.set_class_name("content");
                body.set_class_name("");
            }
        }
    };

    html! {
        <>
            <p>{"Output image"}</p>
            <div class="mask"></div>
            <div class={"img"} onclick={handle_img_fullscreen} style="">
                <div class="loading_anim hidden"></div>
            </div>
        </>
    }
}
