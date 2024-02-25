use actix_web::{get, post, web, web::scope, App, HttpResponse, HttpServer};
use actix_web_lab::web::spa;
use base64_light::*;
use clap::Parser;
use common::Image;
use diesel::{Connection, Insertable, RunQueryDsl, SqliteConnection};
use image::EncodableLayout;
use serde::{Deserialize, Serialize};
use std::error::Error;
use std::fs;
mod schema;
use schema::imgs;

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long, default_value_t = String::from("false"))]
    dev: String,
}

#[derive(Serialize, Insertable)]
#[diesel(table_name = imgs)]
pub struct NewImage<'a> {
    pub title: &'a str,
    pub path: &'a str,
}

#[get("/imgs")]
async fn get_imgs() -> Result<String, Box<dyn Error>> {
    use schema::imgs::dsl::*;

    let url: String = dotenv::var("DB_URL")?;
    let mut conn = SqliteConnection::establish(&url)?;
    let images = imgs.load::<Image>(&mut conn)?;

    Ok(serde_json::to_string(&images).unwrap())
}

#[derive(Deserialize)]
struct UploadData {
    title: String,
    base64: String,
}

// const GALLERY_PATH: &str = "./www/assets/gallery/";

#[post("/upload")]
async fn upload(data: web::Json<UploadData>) -> Result<HttpResponse, Box<dyn Error>> {
    let input_title = data.title.to_string();
    let base64 = data
        .base64
        .to_string()
        .replace("data:image/png;base64,", "");
    let gallery_path: String = dotenv::var("GALLERY_PATH")?;
    let file_number = fs::read_dir(gallery_path)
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
        .unwrap_or(-1)
        + 1;

    let bytes = base64_decode(&base64);

    let img = image::load_from_memory(bytes.as_bytes()).unwrap();
    let gallery_path: String = dotenv::var("GALLERY_PATH")?;
    img.save(format!("{}{}.png", gallery_path, file_number))
        .unwrap();

    use crate::schema::imgs::dsl::*;

    let new_img = NewImage {
        title: &input_title,
        path: &format!("{}.png", file_number),
    };

    let url: String = dotenv::var("DB_URL")?;

    let mut conn = SqliteConnection::establish(&url)?;

    diesel::insert_into(imgs)
        .values(new_img)
        .execute(&mut conn)?;

    Ok(HttpResponse::Ok().into())
}

#[actix_web::main] // or #[tokio::main]
async fn main() -> std::io::Result<()> {
    let args = Args::parse();
    let dev = match args.dev.as_str().to_lowercase().as_str() {
        "false" => false,
        "true" => true,
        _ => panic!("Invalid dev argument"),
    };

    if dev {
        println!("dev mode!");
        return HttpServer::new(|| {
            App::new()
                .app_data(web::JsonConfig::default().limit(10000000))
                .service(scope("/api").service(get_imgs).service(upload))
        })
        .bind(("0.0.0.0", 8000))?
        .run()
        .await;
    }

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
    .bind(("0.0.0.0", 80))?
    .run()
    .await
}
