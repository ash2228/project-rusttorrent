use std::fs;
use std::fs::File;
use std::io::Write;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use crate::structs::*;

#[derive(Serialize, Deserialize, Debug)]
pub enum CustomFiles {
    ClientListFile(Clients)
}

impl CustomFiles {
    pub fn write(&self) {
        let file_name = self.get_file_name();
        let mut file = File::create(file_name).unwrap();
        file.write_all(serde_json::to_string(self).unwrap().as_bytes()).unwrap();
    }
    pub fn get_file_name(&self) -> String {
        let info_hash = crate::GlobalConstants::get_info_hash();
        match self {
            CustomFiles::ClientListFile(_) => {
                format!("client-list_{}.json", info_hash)
            }
        }
    }
    pub fn get_client(&self) -> &Clients {
        match self {
            CustomFiles::ClientListFile(clients) => clients
        }
    }
}