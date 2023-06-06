use crate::errors::{remove_errors, specified_error};
use js_sys::Function;
use wasm_bindgen::JsCast;
use web_sys::{window, Document, FileReader, HtmlInputElement};
use yew::prelude::*;

#[function_component(FileInput)]
pub fn file_input() -> Html {
    let handle_file_input = Callback::from(move |event: Event| {
        let value = event
            .target()
            .unwrap()
            .unchecked_into::<HtmlInputElement>()
            .files()
            .unwrap()
            .get(0)
            .unwrap();

        let window = window().unwrap();
        let document = window.document().unwrap();

        let input_file = Document::query_selector(&document, ".file_upload")
            .unwrap()
            .unwrap();

        let file_name = value.name();
        let file_vec: Vec<&str> = file_name.split('.').collect();

        input_file.set_inner_html(&value.name());
        if *file_vec[file_vec.len() - 1] != *"jpg"
            && *file_vec[file_vec.len() - 1] != *"png"
            && *file_vec[file_vec.len() - 1] != *"jpeg"
        {
            Document::query_selector(&document, ".base64_decoder")
                .unwrap()
                .unwrap()
                .set_inner_html("");

            return specified_error(
                &document,
                String::from("File type not supported use .png, .jpg or .jpeg"),
            );
        } else {
            remove_errors(&document);
        }

        let download_button = Document::query_selector(&document, ".download")
            .unwrap()
            .unwrap();

        let name_full = value.name();
        let vec = name_full.split('.').collect::<Vec<&str>>();
        let name = vec[0];
        let extention = vec[1];

        download_button
            .set_attribute("download", &format!("{}_mosaic.{}", name, extention))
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
