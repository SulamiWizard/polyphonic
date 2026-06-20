use clap::{Parser, Subcommand};
use polyphonic::{Hub, sources::subsonic::Subsonic};
use std::io::{self, Write};

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Search { query: String },
    Play { query: String },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    // create sources
    let subsonic = Subsonic::new("changeme", "guest", "guest");
    let sources: Vec<Box<dyn polyphonic::Source>> = vec![Box::new(subsonic)];

    // Create the client that will search/play music

    let client = polyphonic::Hub::new(sources);
    let search_results = client.search("SR20DET").await;
    println!("{:?}", search_results);

    Ok(())
}
