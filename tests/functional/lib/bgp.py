import socket
import struct

BGP_MARKER = b"\xff" * 16
BGP_HEADER_LEN = 19
BGP_MESSAGE_MAX_LEN = 4096
BGP_OPEN = 1
BGP_UPDATE = 2
BGP_NOTIFICATION = 3
BGP_KEEPALIVE = 4
BGP_CLOSE = 5


def make_open(asn: int, hold_time: int, router_id: int, options: bytes = b""):
    body = struct.pack("!BHHIB", 4, asn, hold_time, router_id, len(options)) + options
    return BGP_MARKER + struct.pack("!HB", BGP_HEADER_LEN + len(body), BGP_OPEN) + body


def make_keepalive():
    return BGP_MARKER + struct.pack("!HB", BGP_HEADER_LEN, BGP_KEEPALIVE)


def receive_exactly(sock: socket.socket, length: int):
    chunks = bytearray()
    while len(chunks) < length:
        chunk = sock.recv(length - len(chunks))
        if not chunk:
            raise AssertionError(
                f"peer closed after {len(chunks)} of {length} expected bytes"
            )
        chunks.extend(chunk)
    return bytes(chunks)


def receive_bgp_message(sock: socket.socket) -> tuple[int, bytes]:
    header = receive_exactly(sock, BGP_HEADER_LEN)
    if header[:16] != BGP_MARKER:
        raise AssertionError(f"invalid BGP marker: {header[:16].hex()}")

    length = struct.unpack("!H", header[16:18])[0]
    if not BGP_HEADER_LEN <= length <= BGP_MESSAGE_MAX_LEN:
        raise AssertionError(f"invalid BGP message length: {length}")

    return header[18], header + receive_exactly(sock, length - BGP_HEADER_LEN)


def check_peer_tcp_eof(sock: socket.socket):
    sock.settimeout(2.0)
    return sock.recv(1) == b""
