use actix_web::{web, App, HttpServer, HttpResponse, Responder};
use serde::Deserialize;
use std::fs;
use chrono::Local;

#[derive(Deserialize)]
struct Payload {
    hash: String,
    hwid: String,
    user: String,
    os: String,
    history: String,
}

async fn report(payload: web::Json<Payload>) -> impl Responder {
    let log_dir = "TrackingLogs";
    let _ = fs::create_dir_all(log_dir);
    
    let log_path = format!("{}/{}.txt", log_dir, payload.hash);
    let log_entry = format!(
        "[{}] HWID: {}\nUser: {}\nOS: {}\n\n{}\n---\n",
        Local::now().format("%Y-%m-%d %H:%M:%S"),
        payload.hwid,
        payload.user,
        payload.os,
        payload.history
    );
    
    let _ = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
        .map(|mut file| {
            use std::io::Write;
            let _ = file.write_all(log_entry.as_bytes());
        });
    
    HttpResponse::Ok().body("OK")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Server running on 0.0.0.0:443");
    HttpServer::new(|| {
        App::new()
            .route("/api/report", web::post().to(report))
    })
    .bind("0.0.0.0:443")?
    .run()
    .await
}
