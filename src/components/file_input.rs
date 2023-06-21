use crate::errors::{remove_errors, specified_error};
use js_sys::Function;
use wasm_bindgen::JsCast;
use web_sys::{window, Document, FileReader, HtmlInputElement};
use yew::prelude::*;

#[function_component(FileInput)]
pub fn file_input() -> Html {
    let handle_file_input = Callback::from(|event: Event| {
        let value = event
            .target()
            .unwrap()
            .unchecked_into::<HtmlInputElement>()
            .files()
            .unwrap()
            .get(0)
            .unwrap();

        gloo_console::log!(value.type_());

        let window = window().unwrap();
        let document = window.document().unwrap();
        remove_errors(&document);

        let input_file = Document::query_selector(&document, ".file_upload")
            .unwrap()
            .unwrap();

        input_file.set_inner_html(&value.name());

        let file_name = match value.type_().as_str() {
            "image/jpeg" => value.name().replace("jpeg", "").replace("jpg", ""),
            "image/png" => value.name().replace("png", ""),
            _ => {
                Document::query_selector(&document, ".base64_decoder")
                    .unwrap()
                    .unwrap()
                    .set_inner_html("");

                return specified_error(
                    &document,
                    String::from("File type not supported use .png, .jpg or .jpeg"),
                );
            }
        };

        let download_button = Document::query_selector(&document, ".download")
            .unwrap()
            .unwrap();

        download_button
            .set_attribute("download", &format!("{}-mosaic.jpg", file_name))
            .unwrap();

        let reader = FileReader::new().unwrap();

        reader.read_as_data_url(&value).unwrap();

        let function = Function::new_with_args(
            "reader",
            "document.querySelector('.base64_decoder').innerHTML = reader.currentTarget.result;",
        );

        reader.set_onload(Some(&function));
    });

    html! {
        <>
            // div that holds the base64 value of the image
            <div class="base64_decoder" style="display: none;"></div>

            // invisble input file
            <div style="width: 0; height: 0; overflow: hidden;">
                <input class="input_file" id="input_file" type="file" onchange={handle_file_input}/>
            </div>

            // label as button for input file
            <div class="widget">
                <p>{"Input image"}</p>
                <label class="file_upload" for="input_file" accept="image/jpeg image/png" >{ "Upload file" }</label>
            </div>
        </>
    }
}
