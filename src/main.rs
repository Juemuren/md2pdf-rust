mod config;
mod converter;

use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;
use crate::converter::Backend;
use crate::converter::chrome::ChromeBackend;

#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    #[arg(short, long)]
    input: PathBuf,

    #[arg(short, long)]
    output: PathBuf,

    #[arg(short, long)]
    config: Option<PathBuf>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let config = config::load_config(args.config)?;
    
    // 初始化后端
    let backend = ChromeBackend::new(config);

    // 开始转换
    println!("Converting {} -> {}", args.input.display(), args.output.display());
    backend.convert(&args.input, &args.output).await?;
    println!("Complete");

    Ok(())
}