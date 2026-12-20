use crate::packet::{BGPMessage, BGP_HEADER_LEN, BGP_MESSAGE_MAX_LEN, parse_header, parse_message};
use std::io::{Read, Write};
use std::net::{IpAddr, Shutdown, SocketAddr, TcpStream};

pub struct Peer {
    pub stream: TcpStream,
    socket_addr: SocketAddr,
}

impl Peer {
    pub fn new(stream: TcpStream, socket_addr: SocketAddr) -> Peer {
        Peer {
            stream,
            socket_addr,
        }
    }

    pub fn close(&mut self) -> Result<(), String> {
        self.stream
            .shutdown(Shutdown::Both)
            .map_err(|err| err.to_string())
    }

    pub fn get_ip(&self) -> IpAddr {
        self.socket_addr.ip()
    }

    pub fn clone_reader(&self) -> Result<PeerReader, String> {
        let cloned_stream = self.stream.try_clone().map_err(|e| e.to_string())?;
        Ok(PeerReader {
            stream: cloned_stream,
        })
    }

    pub fn send_message(&mut self, bgp_msg: BGPMessage) -> Result<(), String> {
        let bytes = bgp_msg.serialize();
        self.stream.write_all(&bytes).map_err(|e| e.to_string())?;

        Ok(())
    }
}

pub struct PeerReader {
    stream: TcpStream,
}

impl PeerReader {
    pub fn recv_message(&mut self) -> Result<BGPMessage, String> {
        let mut buf = [0; BGP_MESSAGE_MAX_LEN];

        // Read exact hdr bytes
        self.stream
            .read_exact(&mut buf[..BGP_HEADER_LEN])
            .map_err(|e| e.to_string())?;
        let hdr = parse_header(&buf[..BGP_HEADER_LEN])?;
        let msg_len = hdr.length as usize;
        if msg_len < BGP_HEADER_LEN || msg_len > BGP_MESSAGE_MAX_LEN {
            return Err(format!(
                "Invalid/unsupported BGP message length: {}",
                msg_len
            ));
        }
        // Once validated, read the rest of the payload bytes
        self.stream
            .read_exact(&mut buf[BGP_HEADER_LEN..msg_len])
            .map_err(|e| e.to_string())?;

        parse_message(&buf[..msg_len])
    }
}
