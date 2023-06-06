use web_sys::Document;

pub fn set_loading(document: &Document, state: bool) {
    let loading_wrap = Document::query_selector(document, ".loading_anim")
        .unwrap()
        .unwrap();

    let output_img_div = Document::query_selector(document, ".img").unwrap().unwrap();
    if state {
        loading_wrap.set_class_name("loading_anim");
        output_img_div.set_class_name("img loading");
    } else {
        loading_wrap.set_class_name("loading_anim hidden");
        output_img_div.set_class_name("img");
    }
}
