use crate::packet::{BGPHeader, BGPMessageType, NotificationMessage, OpenMessage};

pub const BGP_MESSAGE_MAX_LEN: usize = 4096;

pub enum BGPMessage {
    Open(OpenMessage),
    KeepAlive,
    Notification(NotificationMessage),
}

impl BGPMessage {
    pub fn serialize(&self) -> Vec<u8> {
        let hdr_bytes: Vec<u8>;
        let payload_bytes: Vec<u8>;
        let msg_type: BGPMessageType;

        // Serialize payload, get len and type for hdr
        (payload_bytes, msg_type) = match self {
            BGPMessage::Open(open_msg) => (open_msg.serialize_payload(), BGPMessageType::Open),
            BGPMessage::KeepAlive => {
                // No payload to serialize for KeepAlive
                (Vec::new(), BGPMessageType::KeepAlive)
            }
            BGPMessage::Notification(notification_msg) => (
                notification_msg.serialize_payload(),
                BGPMessageType::Notification,
            ),
        };
        // Serialize header using payload len
        hdr_bytes = BGPHeader::new(msg_type, payload_bytes.len() as u16).serialize();

        [hdr_bytes, payload_bytes].concat()
    }
}
