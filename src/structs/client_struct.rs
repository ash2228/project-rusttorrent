use std::net::SocketAddr;
use serde::{Deserialize, Serialize};
use crate::traits::InfoHashTrait;

#[derive(Serialize, Deserialize, Debug)]
pub struct Clients {
    clients: Vec<SocketAddr>
}

impl Clients {
    pub fn new(clients: Vec<SocketAddr>) -> Self {
        Clients {
            clients
        }
    }
    pub fn get_clients(&self) -> &Vec<SocketAddr> {
        &self.clients
    }
}