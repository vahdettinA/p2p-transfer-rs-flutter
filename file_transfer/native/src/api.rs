#![allow(unexpected_cfgs)]

use flutter_rust_bridge::frb;
pub use crate::model::Peer;
use crate::{init_app as init_logic, get_active_peers as get_peers, send_file_to_peer as send_file};

#[frb(init)]
pub fn init_app() {
    // Default handler setup
    flutter_rust_bridge::setup_default_user_utils();
}

pub fn start_services(download_path: String, nickname: String) -> String {
    init_logic(download_path, nickname)
}

pub fn get_discovered_peers() -> Vec<Peer> {
    get_peers()
}

pub fn transfer_file(ip: String, path: String) -> String {
    send_file(ip, path)
}
