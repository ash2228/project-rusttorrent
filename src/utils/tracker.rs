use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::time::timeout;
use crate::utils::parse_bencode;

pub async fn get_client_list(
    trackers: &Vec<String>,
    path_params: &String,
) -> Result<Vec<SocketAddr>, Box<dyn std::error::Error>> {
    let mut client_list: Arc<Mutex<Vec<SocketAddr>>>= Arc::new(Mutex::new(Vec::new()));
    let mut handler = Vec::new();
    for tracker in trackers {
        if (tracker.starts_with("http:")) {
            let path_params = path_params.clone();
            let tracker = tracker.clone();
            let client_list = Arc::clone(&client_list);
            handler.push(tokio::spawn(async move {
                match timeout(
                    Duration::from_secs(10),
                    get_client_list_from_http_tracker(&format!("{tracker}?{path_params}"))
                ).await {
                    Ok(Ok(new_client_list)) => {
                        let mut client_list = client_list.lock().await;
                        client_list.extend_from_slice(&new_client_list);
                    }
                    Ok(Err(e)) => {
                        eprintln!("Error getting client list: {}", e);
                    }
                    Err(e) => eprintln!("Timeout failed")
                }
            }));
        }
    }
    for handler in handler {
        handler.await?;
    }
    Ok(client_list.lock().await.clone())
}

async fn get_client_list_from_http_tracker(
    tracker: &String,
) -> Result<Vec<SocketAddr>, Box<dyn std::error::Error + Send + Sync>> {
    println!("Requesting peer list from this tracker: {}", tracker);
    let response = reqwest::get(tracker).await?;
    let bytes = response.bytes().await?.to_vec();
    let mut cursor = 0;
    let mut info_start = 0;
    let mut info_end = 0;
    let parsed_bencode = parse_bencode(&bytes, &mut cursor, &mut info_start, &mut info_end);
    let mut peers: Vec<SocketAddr> = vec![];
    if let Some(peer_bytes_6) = match parsed_bencode
        .as_dict_ref()
        .get("peers6") {
        Some(peers_6) => Some(peers_6.as_u8_vec()),
        None => None
    } {
        for peer in peer_bytes_6.chunks_exact(18) {
            let ip_bytes = &peer[0..16];
            let port_bytes = &peer[16..18];
            let ip = Ipv6Addr::from([
                ip_bytes[0],
                ip_bytes[1],
                ip_bytes[2],
                ip_bytes[3],
                ip_bytes[4],
                ip_bytes[5],
                ip_bytes[6],
                ip_bytes[7],
                ip_bytes[8],
                ip_bytes[9],
                ip_bytes[10],
                ip_bytes[11],
                ip_bytes[12],
                ip_bytes[13],
                ip_bytes[14],
                ip_bytes[15],
            ]);
            let port = u16::from_be_bytes([port_bytes[0], port_bytes[1]]);
            peers.push(SocketAddr::new(ip.into(), port));
        }
    };
    if let Some(peer_bytes) = match parsed_bencode
        .as_dict_ref()
        .get("peers") {
        Some(peers_) => Some(peers_.as_u8_vec()),
        None => None
    } {
        for peer in peer_bytes.chunks_exact(6) {
            let ip_bytes = &peer[0..4];
            let port_bytes = &peer[4..6];
            let ip = Ipv4Addr::from([
                ip_bytes[0],
                ip_bytes[1],
                ip_bytes[2],
                ip_bytes[3],
            ]);
            let port = u16::from_be_bytes([port_bytes[0], port_bytes[1]]);
            peers.push(SocketAddr::new(ip.into(), port));
        }
    }
    Ok(peers)
}