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
    fn read_message(reader: &mut impl Read) -> Result<BGPMessage, String> {
        let mut buf = [0; BGP_MESSAGE_MAX_LEN];

        // Read exact hdr bytes
        reader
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
        reader
            .read_exact(&mut buf[BGP_HEADER_LEN..msg_len])
            .map_err(|e| e.to_string())?;

        parse_message(&buf[..msg_len])
    }
    pub fn recv_message(&mut self) -> Result<BGPMessage, String> {
        // Use the stream to read the message
        Self::read_message(&mut self.stream)
    }
}

#[cfg(test)]
mod tests {
    use crate::net::PeerReader;
    use crate::packet::BGPMessage;
    use std::cmp::min;
    use std::io::Read;

    // Valid BGP OPEN msg
    const OPEN_MSG_BYTES: [u8; 29] = [
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, // marker
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, // marker
        0x00, 0x1d, 0x01, // length=29, type=OPEN
        0x04, 0xfd, 0xe9, 0x00, 0x5a, // version=4, ASN=65001, hold time=90
        0xc0, 0xa8, 0x00, 0x01, 0x00, // router ID=192.168.0.1, options length=0
    ];
    const KEEPALIVE_MSG_BYTES: [u8; 19] = [
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, // marker
        0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, // marker
        0x00, 0x13, 0x04, // length=19, type=KEEPALIVE
    ];

    struct ShortReader<R: Read> {
        read_cursor: R,
        max_bytes: usize,
    }
    impl<R: Read> Read for ShortReader<R> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            assert!(self.max_bytes > 0, "max_bytes must be greater than 0");
            let bytes_to_read = min(buf.len(), self.max_bytes);
            self.read_cursor.read(&mut buf[..bytes_to_read])
        }
    }

    #[test]
    fn test_peer_read_complete_message() {
        let mut reader = &OPEN_MSG_BYTES[..];

        let msg = PeerReader::read_message(&mut reader).expect("Valid OPEN message");
        let BGPMessage::Open(open_msg) = msg else {
            panic!("Could not parse OPEN message");
        };

        assert_eq!(open_msg.version, 4);
        assert_eq!(open_msg.asn, 65001);
        assert_eq!(open_msg.hold_time, 90);
        assert_eq!(open_msg.bgp_id, 0xc0a80001); // 192.168.0.1
        assert_eq!(open_msg.opt_len, 0);
        assert_eq!(open_msg.opts.len(), 0);
    }

    #[test]
    fn test_peer_read_partial_message() {
        let mut reader = ShortReader {
            read_cursor: &OPEN_MSG_BYTES[..],
            max_bytes: 3,
        };

        let msg = PeerReader::read_message(&mut reader).expect("Valid OPEN message");
        let BGPMessage::Open(open_msg) = msg else {
            panic!("Could not parse OPEN message");
        };

        assert_eq!(open_msg.version, 4);
        assert_eq!(open_msg.asn, 65001);
        assert_eq!(open_msg.hold_time, 90);
        assert_eq!(open_msg.bgp_id, 0xc0a80001); // 192.168.0.1
        assert_eq!(open_msg.opt_len, 0);
        assert_eq!(open_msg.opts.len(), 0);
    }

    #[test]
    fn test_peer_reads_one_frame_at_a_time() {
        let combined_bytes_vec: Vec<u8> = [&OPEN_MSG_BYTES[..], &KEEPALIVE_MSG_BYTES[..]].concat();
        let mut reader: &[u8] = &combined_bytes_vec[..];

        // Should ONLY read the first frame (OPEN) and not the second (KEEPALIVE)
        let open_msg = PeerReader::read_message(&mut reader).expect("Valid OPEN message");
        let BGPMessage::Open(open_msg) = open_msg else {
            panic!("Could not parse OPEN message");
        };

        // Assert reader advanced to the next frame (KEEPALIVE)
        assert_eq!(reader.len(), KEEPALIVE_MSG_BYTES.len());

        // Parse the second frame (KEEPALIVE)
        let keepalive_msg = PeerReader::read_message(&mut reader).expect("Valid KEEPALIVE message");
        let BGPMessage::KeepAlive = keepalive_msg else {
            panic!("Could not parse KEEPALIVE message");
        };
    }

    #[test]
    fn test_peer_rejects_truncated_open() {
        let mut reader: &[u8] = &OPEN_MSG_BYTES[..(OPEN_MSG_BYTES.len() - 5)]; // Truncate last 5 bytes

        // Should fail when it early EOF
        let result = PeerReader::read_message(&mut reader);
        assert!(result.is_err());
    }
}
