use anyhow::{Result, Error};
use serde::Serialize;
use serde_json;

pub trait Serializable {
    fn to_json(&self) -> Result<String> where Self: Serialize {
        serde_json::to_string(self).map_err(|e| Error::new(e))
    }
    fn from_json(&mut self, json: &str) -> Result<()>;
}