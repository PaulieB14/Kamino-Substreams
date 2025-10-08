use std::io::Result;
use prost_build::Config;

fn main() -> Result<()> {
    let mut config = Config::new();
    config.compile_protos(
        &["proto/kamino.proto"],
        &["proto"],
    )?;
    Ok(())
}
