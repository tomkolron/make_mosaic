use actix_files::NamedFile;
use actix_multipart::Multipart;
use actix_web::web::PayloadConfig;
use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use base64_light::*;
use futures_util::StreamExt as _;
use image::EncodableLayout;
use jpeg_decoder::Decoder;
use mysql::prelude::*;
use mysql::*;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs;
use std::io::Write;

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Image {
    id: i32,
    title: String,
    path: String,
}

#[get("/api/imgs")]
async fn get_imgs() -> impl Responder {
    let url = "mysql://root:tom054@localhost:3306/imgs";
    let pool = Pool::new(url).unwrap();
    let mut conn = pool.get_conn().unwrap();
    let imgs = conn
        .query_map("SELECT * from imgs", |(id, title, path)| Image {
            id,
            title,
            path,
        })
        .unwrap();
    serde_json::to_string(&imgs).unwrap()
}

// #[get("/api/img/{img}")]
// async fn img(img: web::Path<String>) -> impl Responder {
//     let path: PathBuf = format!("./gallery/{}", img).parse().unwrap();
//     NamedFile::open(path).unwrap()
// }
//
#[derive(Deserialize)]
struct UploadData {
    title: String,
    base64: String,
}

const GALLERY_PATH: &str = "../frontend/assets/gallery/";

#[post("/api/upload")]
async fn upload(data: web::Json<UploadData>) -> Result<HttpResponse, Box<dyn Error>> {
    let title = data.title.to_string();
    let base64 = data.base64.to_string();

    let file_number = fs::read_dir(GALLERY_PATH)
        .unwrap()
        .map(|file| {
            file.unwrap()
                .file_name()
                .into_string()
                .unwrap()
                .split('.')
                .collect::<Vec<&str>>()
                .first()
                .unwrap()
                .parse::<i32>()
                .unwrap()
        })
        .max()
        .unwrap()
        + 1;

    let bytes = base64_decode(&base64);

    let img = image::load_from_memory(bytes.as_bytes())?;
    img.save(format!("{}{}.jpg", GALLERY_PATH, file_number))?;

    // while let Some(item) = payload.next().await {
    //     let mut field = item?;
    //     while let Some(chunk) = field.next().await {
    //         let mut file = std::fs::File::create("a.jpg")?;
    //         file.write_all(&chunk?.as_bytes()).unwrap();
    //         // let image = image::load_from_memory(&chunk?.as_bytes())?;
    //         // image.save(format!("{}{}.jpg", GALLERY_PATH, file_number))?;
    //     }
    // }

    let url = "mysql://root:tom054@localhost:3306/imgs";
    let pool = Pool::new(url)?;
    let mut conn = pool.get_conn()?;
    let _upload: Vec<String> = conn.exec(
        r"INSERT INTO imgs (title, path)
            VALUES (:title, :path)",
        params! {
            "title" => title,
            "path" => format!("{}.jpg", file_number)
        },
    )?;

    Ok(HttpResponse::Ok().into())
}

#[actix_web::main] // or #[tokio::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .app_data(web::JsonConfig::default().limit(10000000))
            .service(get_imgs)
            .service(upload)
    })
    .bind(("127.0.0.1", 8000))?
    .run()
    .await
}
