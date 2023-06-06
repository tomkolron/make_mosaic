use web_sys::Document;

pub fn unkown_error(document: Document) {
    Document::query_selector(&document, ".error")
        .unwrap()
        .unwrap()
        .set_inner_html("Unkown error try a diffrent image or try again later");

    Document::query_selector(&document, ".loading_anim")
        .unwrap()
        .unwrap()
        .set_class_name("loading_anim hidden");

    Document::query_selector(&document, ".download")
        .unwrap()
        .unwrap()
        .set_class_name("download hidden");

    let img = Document::query_selector(&document, ".img")
        .unwrap()
        .unwrap();

    img.set_class_name("img");
    img.set_attribute("style", "background-image: none;")
        .unwrap();
}

pub fn specified_error(document: &Document, error: String) {
    Document::query_selector(document, ".error")
        .unwrap()
        .unwrap()
        .set_inner_html(&error);

    Document::query_selector(document, ".loading_anim")
        .unwrap()
        .unwrap()
        .set_class_name("loading_anim hidden");

    Document::query_selector(document, ".download")
        .unwrap()
        .unwrap()
        .set_class_name("download hidden");

    let img = Document::query_selector(document, ".img").unwrap().unwrap();

    img.set_class_name("img");
    img.set_attribute("style", "background-image: none;")
        .unwrap();
}

pub fn remove_errors(document: &Document) {
    Document::query_selector(document, ".error")
        .unwrap()
        .unwrap()
        .set_inner_html("");
}
