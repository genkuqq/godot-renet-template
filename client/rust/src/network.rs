use std::{
    net::{Ipv4Addr, SocketAddr, UdpSocket},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::{Duration, Instant, SystemTime},
};

use godot::prelude::*;
use renet::{ConnectionConfig, DefaultChannel, RenetClient};
use renet_netcode::{ClientAuthentication, NetcodeClientTransport};

#[derive(GodotClass)]
#[class(base=Node)]
pub struct Network {
    base: Base<Node>,
}
#[godot_api]
impl INode for Network {
    fn init(base: Base<Node>) -> Self {
        Self { base }
    }
    fn ready(&mut self) {
        let server_addr: SocketAddr = format!("127.0.0.1:5002").parse().unwrap();
        let connection_config = ConnectionConfig::default();
        let mut client = RenetClient::new(connection_config);
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        let current_time = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap();
        let client_id = current_time.as_millis() as u64;
        let authentication = ClientAuthentication::Unsecure {
            server_addr,
            client_id,
            user_data: None,
            protocol_id: 0,
        };

        let mut transport =
            NetcodeClientTransport::new(current_time, authentication, socket).unwrap();

        let mut last_updated = Instant::now();
        thread::spawn(move || {
            loop {
                let now = Instant::now();
                let duration = now - last_updated;
                last_updated = now;

                client.update(duration);
                transport.update(duration, &mut client).unwrap();

                if client.is_connected() {
                    godot_print!("connected");
                }

                transport.send_packets(&mut client).unwrap();
                thread::sleep(Duration::from_millis(50));
            }
        });
    }
}
