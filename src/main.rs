mod config;

use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    // Load configuration
    let cfg = config::load()?;
    println!("Loaded config: {:?}", cfg);

    println!("Hello, nanobot!");
    Ok(())
}
