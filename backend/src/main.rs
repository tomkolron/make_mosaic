use actix_web::{get, post, web, web::scope, App, HttpResponse, HttpServer};
use actix_web_lab::web::spa;
use base64_light::*;
use image::EncodableLayout;
use mysql::prelude::*;
use mysql::*;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs;

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Image {
    id: i32,
    title: String,
    path: String,
}

#[get("/imgs")]
async fn get_imgs() -> Result<String, Box<dyn Error>> {
    dotenv::from_filename(".env")?;
    let url: String = dotenv::var("DB_URL")?;

    let pool = Pool::new(url.as_str())?;
    let mut conn = pool.get_conn()?;
    let imgs = conn.query_map("SELECT * from imgs", |(id, title, path)| Image {
        id,
        title,
        path,
    })?;
    Ok(serde_json::to_string(&imgs).unwrap())
}

#[derive(Deserialize)]
struct UploadData {
    title: String,
    base64: String,
}

const GALLERY_PATH: &str = "./www/assets/gallery/";

#[post("/upload")]
async fn upload(data: web::Json<UploadData>) -> Result<HttpResponse, Box<dyn Error>> {
    let title = data.title.to_string();
    let base64 = data
        .base64
        .to_string()
        .replace("data:image/png;base64,", "")
        .replace("data:image/jpeg;base64,", "");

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

    dotenv::from_filename(".env")?;
    let url: String = dotenv::var("DB_URL")?;

    let pool = Pool::new(url.as_str())?;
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
            .service(scope("/api").service(get_imgs).service(upload))
            .service(
                spa()
                    .index_file("./www/index.html")
                    .static_resources_mount("/")
                    .static_resources_location("./www/")
                    .finish(),
            )
    })
    .bind(("0.0.0.0", 8000))?
    .run()
    .await
}
