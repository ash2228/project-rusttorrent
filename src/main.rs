mod traits;
mod structs;
mod enums;
mod utils;
pub mod GlobalConstants;

use structs::*;
use enums::*;
use utils::*;
use sha1::{Digest, Sha1};
use std::fs;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;
use crate::GlobalConstants::set_info_hash;

// Constants
static PEER_ID: &str = "-RS0001-aB3k92PqLmX7";
static PORT: &str = "6881";
static BUFF_SIZE: usize = 8192;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Check for arguments;
    let torrent_file_path = get_cleaned_input();
    // check for file
    let file = fs::read(torrent_file_path).expect("Error reading torrent file");
    // // parse file
    let mut info_start: usize = 0;
    let mut info_end: usize = 0;
    let mut cursor: usize = 0;
    let parsed_bencode = match parse_bencode(&file, &mut cursor, &mut info_start, &mut info_end) {
        Bencode::Dictionary(bencode) => bencode,
        _ => panic!("Unexpected dictionary"),
    };
    let info_dir = file[info_start..info_end].to_vec();
    let info_hash = Sha1::digest(&info_dir);
    let info_hash_hex = hex::encode(info_hash);
    set_info_hash(info_hash_hex.clone());
    println!("info hash: {}", info_hash_hex);
    let announce_list = match parsed_bencode
        .get("announce-list")
        .expect("Missing announce-list")
    {
        Bencode::List(announce_list) => announce_list,
        _ => panic!("Unexpected announce-list type"),
    };
    let mut trackers: Vec<String> = Vec::new();
    for outer_list in announce_list {
        for inner_list in outer_list.as_list_list() {
            trackers.extend(inner_list.into_string_vec());
        }
    }
    // building client & request
    let total_file_size = match parsed_bencode
        .get("info")
        .expect("info was expected")
        .as_dict_ref()
        .get("length")
    {
        Some(v) => v.as_i64(),
        None => match parsed_bencode
            .get("info")
            .expect("info was expected")
            .as_dict_ref()
            .get("files")
        {
            Some(v) => v
                .as_list_list()
                .iter()
                .map(|x| {
                    x.as_dict_ref()
                        .get("length")
                        .expect("Length not present")
                        .as_i64()
                })
                .sum(),
            None => panic!("Expected files or length"),
        },
    };
    println!("total file size: {}", total_file_size);
    let info_hash_query = format!(
        "info_hash={}",
        info_hash
            .iter()
            .map(|x| format!("%{:02X}", x))
            .collect::<String>()
    );
    let peer_id_query = format!("peer_id={}", PEER_ID);
    let port_query = format!("port={}", PORT);
    let upload_query = format!("uploaded={}", 0);
    let download_query = format!("downloaded={}", 0);
    let left_query = format!("left={}", total_file_size);
    let compact_query = format!("compact={}", 1);
    let event_query = format!("event={}", "started");
    let path_params = format!(
        "{info_hash_query}&{peer_id_query}&{port_query}&{upload_query}&{download_query}&{event_query}&{left_query}&{compact_query}"
    );
    // check which tracker has the client list
    let client_list = Clients::new(get_client_list(&trackers, &path_params).await?);
    println!("client_list: {:#?}", client_list.get_clients());
    let client_file = CustomFiles::ClientListFile(client_list);
    client_file.write();
    let mut handshake = Vec::with_capacity(68);

    handshake.push(19);
    handshake.extend_from_slice(b"BitTorrent protocol");
    handshake.extend_from_slice(&[0u8; 8]);
    handshake.extend_from_slice(&info_hash);
    handshake.extend_from_slice(&PEER_ID.as_bytes());
    // Get pieces from the client
    get_pieces(client_file.get_client().get_clients(), &handshake).await?;
    Ok(())
}

async fn get_pieces(
    client_list: &Vec<SocketAddr>,
    handshake: &Vec<u8>,
) -> Result<(), Box<dyn std::error::Error>> {
    for clients in client_list.chunks_exact(4) {
        let mut handles = Vec::new();
        for client in clients {
            let client = *client;
            let handshake = handshake.clone();
            println!("sending handshake: {:?} to {:?}", handshake, client);
            handles.push(tokio::spawn(async move {
                let mut stream =
                    match timeout(Duration::from_secs(4), TcpStream::connect(client)).await {
                        Ok(Ok(stream)) => stream,
                        Ok(Err(e)) => {
                            println!("Failed to connect to {}: {}", client, e);
                            return;
                        }
                        Err(_) => {
                            println!("Connection timeout: {}", client);
                            return;
                        }
                    };
                if let Err(e) = stream.write_all(&handshake).await {
                    println!("Failed: {e}");
                    return;
                }
                let mut buff = [0u8; BUFF_SIZE];
                loop {
                    match timeout(
                        Duration::from_secs(4),
                         stream.read(&mut buff)
                    ).await {
                        Ok(Ok(n)) => match n {
                            0 => break,
                            _ => println!("read {} bytes", n)
                        },
                        Ok(Err(e)) => {
                            println!("Failed: {e}");
                            break;
                        }
                        Err(e) => {
                            eprintln!("{e}");
                            break;
                        }
                    }
                }
            }));
        }
        for handle in handles {
            let _ = handle.await;
        }
    }
    Ok(())
}

async fn open_connection() {}
