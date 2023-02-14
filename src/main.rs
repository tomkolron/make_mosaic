use chrono::offset::Local;
use gloo_console::log;
use image::{ImageOutputFormat, Rgb, RgbImage};
use std::io::Cursor;
use yew::prelude::*;

mod img_utils;
use img_utils::{base64_to_img, img_to_base64, resize_img};

#[function_component]
fn App() -> Html {
    let exec_time = use_state(|| String::from(""));
    let base64_str = use_state(|| String::from(""));

    let test_time = {
        let exec_time = exec_time.clone();
        let base64_str = base64_str.clone();
        move |_| {
            let start_time = Local::now();
            let img = base64_to_img(String::from("data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAACAAAAAgCAYAAABzenr0AAAFZ0lEQVR4Aa1We4hUZRQ/39y5M/fOOrsz6+rWpiu6urqhLmqar4pCCu1Br3+KRA0hQQghJEoCIxV6KIIFm5VGBeUfFhGpSUhEZAomZSRZio9stdyZ2Z2d+5g7936d37xyZnceuznMb77vnO985/zuOd937oj7NjxA9XzemnTvwt5Tp5doqj4L9pZjnuq4a+kXa05+fAbyaFGTwOaz6gFtMLNcI1GMYZEky8uJ1xTR2/XgskfXXzj8Q04zst+KBD5YvW3c1Ze2nGhNexODIa3oVTEtaUgSppsh0/Uo4UnqczySmtL75myvrWhY52RYAki3/8sjRyPhMaQHAxSQIv+8RDKdJs9xyMxkBIjEWC6QQMxdC8R/qYKiBvzl61vMzvdbvj2+qqntZkkcnDRNMogsCxDCTpNip2VDOi11x5G836dzNjQfUcz10etngxc3dhjtrK/ry9tK7drPX1zVFA5LamqUFIlIao4QoQSaRgQZpIIBIQIB8qkqhQRJXfFTVFF47tE//fbEHnf6FqrzU0Jg75wnOiPRRso/eS7wuLE86kQtUR414mzkMpMnofv9EiQQL+LLZT/xy5lNG557m42hrY4SAvLgoT0l5iEODEVDiAjAvAKQBV3xZbOAGzKnp2dlBdMSdZEAGDtXLy9RbT7SXOdszQ2TKGXkNhTGnFT8RRmuz4KW92gdO7W7aFRl4i+sdR/5pj3NAk44DhkTEBRLSDIsIhDByOtZPQjyQSzcCKgBZCHuugQSDe4gH9DaVcjzJUpevNSVNJLZ6+WmUkQD7KB/QFAiIeivK7kR87LgimMRAAKAJgck0EyqRFahq4ZiBgpGlp2gkK2SywofXzVhB3jGXz50lH9qlrK9AIG9tA2RD66ffGnOWE4iK23mTmRerjQUCZxbvfIr5aM9FBY+UjOKCHPP4RySCATJVTmVqRTE4tMKDozuVAjkJvsp5WfafF11oQhVkrdz+zNcP6r6KRKA8XonQ0YixTeNT3+yX4QC3IR4O4LxkP0iKCaunXtyhzsh5ASC8yRjGoKET6YnT7lElGRN9W/xDMDMmdH5XiroEzHLJCvjkJG2BAIBWAcwBzDHOkbYyqRNSekJyMDglKlbMdZCCYGl2157IW5ZCC5M7vdwjCAAUg04whMAdHAOG9ji5WRZuaxo3AhOrlv3IdZrYcjLaO3xa98Hr/y9qFkKCqHFBvVs7XVuu+XOCoGhR+YMvoIhbsmNjz/58LN9330OfS34yw3G7Nt/z5/z55kU4u7HLxmyTaH51SyJctuCXAgOeUw0KusNDvuSEkCBw/jQocPjrxoGxYQkg0lwmkWciSDN1wM6rBn85DaXDGjeuasVfurFkBIUNq5ou3NyaMeOc62cCd1xidttdgllwcRgYtkxoGDIItjUNLhtcSvf4KxY148ydWHnsIa/Jy8kfp3Z9vIcEZ3Ye/nyXIck+bkQhQw4mkoOv3wsvroZz6No16yDr3TrM4d1VkU5pATltrs7/Wvvf3X79FRDQ+y8Y1NcumSqCgnDJgTvU9WYfdP4o5s7nBXle+uRaxKAE/zz/WT5tLF3P//iov5MhixuPiCBtRmdtx57d0HLYsxHg4pnoJqzFfrsZY2f7t83wbCa33hsVrH5VNtTaa2uDJRvPmD+/PXip9Y8Pf+2Owj/osrXRyKPigACNFmp8fEJrVt7/vhtCeTRYkgjqtfRqtTJd0ghmud2b613z3B2o85AwdkJ46dNXe6UzwrySMf/TQABTyvnHrk9PHcNmhfkkeCGEEDAY8kf91I80TFSEjeMAEjgdmBESeolUrEVw9FogBZ+zRffNy08KdroRja2a7dM6m6Z1g/9cP7+BVmQgs7t3ZE5AAAAAElFTkSuQmCC"));

            let mut img = RgbImage::new(512, 512);
            for x in 0..512 {
                for y in 0..256 {
                    img.put_pixel(x, y, Rgb([255, 0, 0]));
                }
            }

            let mut img_bytes: Vec<u8> = Vec::new();
            img.write_to(&mut Cursor::new(&mut img_bytes), ImageOutputFormat::Png)
                .unwrap();
            let res_base64 = base64::encode(img_bytes);
            base64_str.set(format!("data:image/png;base64,{}", res_base64));

            exec_time.set(format!(
                "{}",
                (Local::now() - start_time).num_milliseconds()
            ));
        }
    };

    let start_html = html! {
        <div>
            <p>{ exec_time.as_str() }</p>
            <button onclick={test_time}>{ "test time" }</button>
            <div style={format!("width: 512; height: 512; background: url({});", base64_str.as_str())}></div>
        </div>
    };

    start_html
}

fn main() {
    yew::Renderer::<App>::new().render();
}
