use web_sys::Document;

pub fn unkown_error(document: Document) {
    Document::query_selector(&document, ".error")
        .unwrap()
        .unwrap()
        .set_inner_html("Unkown error try a diffrent image or try again later");
}

pub fn specified_error(document: &Document, error: String) {
    Document::query_selector(document, ".error")
        .unwrap()
        .unwrap()
        .set_inner_html(&error);
}

pub fn remove_errors(document: &Document) {
    Document::query_selector(document, ".error")
        .unwrap()
        .unwrap()
        .set_inner_html("");
}
