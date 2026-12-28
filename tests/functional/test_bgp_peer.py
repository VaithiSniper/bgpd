import struct

import pytest
from lib.bgp import (
    BGP_HEADER_LEN,
    BGP_KEEPALIVE,
    BGP_NOTIFICATION,
    BGP_OPEN,
    check_peer_tcp_eof,
    make_keepalive,
    make_open,
    receive_bgp_message,
)


@pytest.mark.parametrize(
    "send_keepalive_with_open",
    [False, True],
    ids=["sequential", "back-to-back"],
)
def test_open_keepalive_handshake(daemon, peer_socket, send_keepalive_with_open):
    peer_open = make_open(
        asn=65002,
        hold_time=30,
        router_id=0x7F000002,
    )
    peer_keepalive = make_keepalive()

    msg_list = "OPEN + KEEPALIVE" if send_keepalive_with_open else "OPEN"
    print(f"Sending BGP messages to bgpd: {msg_list}")
    peer_socket.sendall(
        peer_open + (peer_keepalive if send_keepalive_with_open else b"")
    )

    message_type, response_open = receive_bgp_message(peer_socket)
    print("Received BGP OPEN message from bgpd")
    assert message_type == BGP_OPEN
    assert len(response_open) == 29
    assert struct.unpack("!H", response_open[16:18])[0] == len(response_open)

    version, peer_as, hold_time, router_id, options_length = struct.unpack(
        "!BHHIB", response_open[BGP_HEADER_LEN:]
    )
    assert version == 4
    assert peer_as == 65001
    assert hold_time == 30
    assert router_id == 0x7F000001
    assert options_length == 0
    assert len(response_open) - BGP_HEADER_LEN == 10

    print("Received BGP KEEPALIVE message from bgpd")
    message_type, response_keepalive = receive_bgp_message(peer_socket)
    assert message_type == BGP_KEEPALIVE
    assert len(response_keepalive) == BGP_HEADER_LEN
    assert struct.unpack("!H", response_keepalive[16:18])[0] == BGP_HEADER_LEN

    if not send_keepalive_with_open:
        print("Sending BGP KEEPALIVE to bgpd")
        peer_socket.sendall(peer_keepalive)

    daemon.wait_for_log('"to"="Established"')


def test_router_accepts_new_session_after_disconnect(daemon, peer_socket):
    print(f"Peer #1: Listening on: {peer_socket}")
    peer_open = make_open(
        asn=65002,
        hold_time=30,
        router_id=0x7F000002,
    )
    peer_keepalive = make_keepalive()
    print("Peer #1: Sending BGP messages to bgpd: OPEN + KEEPALIVE")
    peer_socket.sendall(peer_open + peer_keepalive)

    message_type, _ = receive_bgp_message(peer_socket)
    assert message_type == BGP_OPEN
    print("Peer #1: Received BGP OPEN message from bgpd")

    message_type, _ = receive_bgp_message(peer_socket)
    assert message_type == BGP_KEEPALIVE
    print("Peer #1: Received BGP KEEPALIVE message from bgpd")

    _, end_marker = daemon.wait_for_log('"to"="Established"')
    print("Peer #1: Established session successfully, now closing the connection")
    peer_socket.close()

    _, end_marker = daemon.wait_for_log(
        '"m"="Peer disconnected"', start_offset=end_marker
    )

    with daemon.connect() as peer_new_socket:
        print(f"Peer #2: Listening on: {peer_new_socket}")
        peer_new_socket.sendall(peer_open + peer_keepalive)

        message_type, _ = receive_bgp_message(peer_new_socket)
        assert message_type == BGP_OPEN
        print("Peer #2: Received BGP OPEN message from bgpd")

        message_type, _ = receive_bgp_message(peer_new_socket)
        assert message_type == BGP_KEEPALIVE
        print("Peer #2: Received BGP KEEPALIVE message from bgpd")

        daemon.wait_for_log('"to"="Established"', start_offset=end_marker)
        print("Peer #2: Established session successfully, now closing the connection")


def test_hold_timer_expiry_sends_notification_and_closes_session(daemon, peer_socket):
    print(f"Peer #1: Listening on: {peer_socket}")
    peer_open = make_open(
        asn=65002,
        hold_time=3,
        router_id=0x7F000002,
    )
    peer_keepalive = make_keepalive()
    print("Peer #1: Sending BGP messages to bgpd: OPEN + KEEPALIVE")
    peer_socket.sendall(peer_open + peer_keepalive)

    message_type, _ = receive_bgp_message(peer_socket)
    assert message_type == BGP_OPEN
    print("Received BGP OPEN message from bgpd")

    message_type, _ = receive_bgp_message(peer_socket)
    assert message_type == BGP_KEEPALIVE
    print("Received BGP KEEPALIVE message from bgpd")

    _, end_marker = daemon.wait_for_log('"to"="Established"')
    print(
        "Peer #1: Established session successfully, now waiting for hold timer expiry"
    )

    while True:
        message_type, frame = receive_bgp_message(peer_socket)
        if message_type == BGP_KEEPALIVE:
            continue
        # Expecting NOTIFICATION
        assert message_type == BGP_NOTIFICATION, (
            f"Unexpected message type: {message_type}"
        )
        print("Received BGP NOTIFICATION message from bgpd")
        assert (
            frame[BGP_HEADER_LEN:] == b"\x04\x00"
        )  # Check errcode and errsubcode and no data
        break
    assert check_peer_tcp_eof(peer_socket), (
        "Peer socket should be closed after notification"
    )

    _, end_marker = daemon.wait_for_log(
        '"m"="HOLD timer expired, tearing down session"', start_offset=end_marker
    )
    print("Hold timer expired, waiting for notification and session closure")
    _, end_marker = daemon.wait_for_log(
        '"m"="Tearing down connection with peer"', start_offset=end_marker
    )
