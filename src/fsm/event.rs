use crate::fsm::BGPState;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum BGPEvent {
    OpenReceived,
    KeepAliveReceived,
    NotificationReceived,
    HoldTimerExpired,
    PeerDisconnected,
    LocalStart,
    SessionTerminated,
}

pub fn on_event(current_state: BGPState, event: BGPEvent) -> Result<BGPState, String> {
    match (current_state, event) {
        (BGPState::Idle, BGPEvent::LocalStart) => Ok(BGPState::OpenSent),
        (BGPState::Idle, BGPEvent::OpenReceived) => Ok(BGPState::OpenConfirm),
        (BGPState::OpenSent, BGPEvent::OpenReceived) => Ok(BGPState::OpenConfirm),
        (BGPState::OpenConfirm, BGPEvent::KeepAliveReceived) => Ok(BGPState::Established),
        (BGPState::Established, BGPEvent::KeepAliveReceived) => Ok(BGPState::Established),
        (_, BGPEvent::PeerDisconnected) => Ok(BGPState::Idle),
        (_, BGPEvent::HoldTimerExpired) => Ok(BGPState::Idle),
        (_, BGPEvent::NotificationReceived) => Ok(BGPState::Idle),
        (_, BGPEvent::SessionTerminated) => Ok(BGPState::Idle),
        _ => Err(format!(
            "Invalid FSM transition: current_state={:?}, event={:?}",
            current_state, event
        )),
    }
}

#[cfg(test)]
mod tests {
    use crate::fsm::{BGPEvent, BGPState, on_event};

    #[test]
    fn test_keepalive_establishes_only_after_open() {
        let mut event = BGPEvent::KeepAliveReceived;

        // KeepAliveReceived has no effect in Idle/OpenSent state
        assert!(on_event(BGPState::Idle, event).is_err());
        assert!(on_event(BGPState::OpenSent, event).is_err());

        // Now simulate receiving an Open message
        let mut current_state = BGPState::Idle;
        event = BGPEvent::OpenReceived;
        current_state =
            on_event(current_state, event).expect("Failed to transition from Idle to OpenConfirm");
        assert_eq!(BGPState::OpenConfirm, current_state);
        // Now simulate receiving a KeepAlive message and going to Established state
        event = BGPEvent::KeepAliveReceived;
        current_state = on_event(current_state, event)
            .expect("Failed to transition from OpenConfirm to Established");
        assert_eq!(BGPState::Established, current_state);
    }
}
