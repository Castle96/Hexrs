use crate::Params;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

const PRESET_FILE: &str = "hexrs-presets.json";

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Presets {
    pub slots: [Option<Params>; 3],
}

impl Presets {
    pub fn load() -> Self {
        let path = Path::new(PRESET_FILE);
        if !path.exists() {
            return Self::default();
        }

        let file = match File::open(path) {
            Ok(file) => file,
            Err(_) => return Self::default(),
        };

        let reader = BufReader::new(file);
        serde_json::from_reader(reader).unwrap_or_default()
    }

    pub fn save(&self) -> Result<()> {
        let file = File::create(PRESET_FILE).context("Unable to create preset file")?;
        let writer = BufWriter::new(file);
        serde_json::to_writer_pretty(writer, &self).context("Unable to write preset data")?;
        Ok(())
    }
}
