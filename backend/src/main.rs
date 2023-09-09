use actix_files::NamedFile;
use actix_web::{get, http::StatusCode, post, web, App, HttpResponse, HttpServer, Responder};
use base64_light::*;
use image::EncodableLayout;
use mysql::prelude::*;
use mysql::*;
use serde::{Deserialize, Serialize};
use std::fs;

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

#[derive(Deserialize, Debug)]
struct UploadData {
    title: String,
    base64: String,
}

#[post("/api/upload")]
async fn upload(data: web::Json<UploadData>) -> impl Responder {
    let base64 = data.base64.to_string();
    let title = data.title.to_string();

    let bytes = base64_decode(base64.as_str());

    let image = image::load_from_memory(bytes.as_bytes()).unwrap();

    let file_number = fs::read_dir("../frontend/assets/gallery/")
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

    image
        .save(format!("../frontend/assets/gallery/{}.jpg", file_number))
        .unwrap();
    let url = "mysql://root:tom054@localhost:3306/imgs";
    let pool = Pool::new(url).unwrap();
    let mut conn = pool.get_conn().unwrap();
    let _upload: Vec<String> = conn
        .exec(
            r"INSERT INTO imgs (title, path)
            VALUES (:title, :path)",
            params! {
                "title" => title,
                "path" => format!("{}.jpg", file_number)
            },
        )
        .unwrap();

    "OK".to_string()
}

#[actix_web::main] // or #[tokio::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| App::new().service(get_imgs).service(upload))
        .bind(("127.0.0.1", 8000))?
        .run()
        .await
}
