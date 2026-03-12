use reqwest::StatusCode;
use std::time::{Duration, Instant};

#[tokio::main]

async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let start_time: Instant = Instant::now();

    tokio::spawn(heartbeat(0));
    let (status_1, status_2) = tokio::join!(
        get_status("https://www.nvidia.com"),
        get_status("https://www.google.com")
    );

    println!("status 1: {}", status_1.unwrap());
    println!("status 2: {}", status_2.unwrap());

    println!(
        "Overall execution time: {}ms",
        start_time.elapsed().as_millis()
    );

    Ok(())
}

async fn get_status(url: &str) -> Result<StatusCode, Box<dyn std::error::Error>> {
    let start_time = Instant::now();
    let response = reqwest::get(url).await?;

    let status_code: StatusCode = response.status();
    let duration = start_time.elapsed().as_millis();

    println!("Took {}ms to fetch url '{}'.", duration, url);
    Ok(status_code)
}

async fn heartbeat(mut num: u32) {
    loop {
        println!("beating... {}", num);
        tokio::time::sleep(Duration::from_millis(25)).await;
        num += 1;
    }
}
