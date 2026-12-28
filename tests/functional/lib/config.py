import socket
from pathlib import Path


def free_loopback_port():
    with socket.socket() as reservation:
        reservation.bind(("127.0.0.1", 0))
        return reservation.getsockname()[1]


def write_passive_config(
    path: Path,
    listen_port: int,
    *,
    router_id: str = "127.0.0.1",
    local_as: int = 65001,
    peer_as: int = 65002,
    keepalive_interval: int = 10,
    hold_interval: int = 30,
):
    config = "\n".join(
        [
            f'router_id = "{router_id}"',
            f"local_as = {local_as}",
            f'listen_addr = "127.0.0.1:{listen_port}"',
            f"keepalive_interval = {keepalive_interval}",
            f"hold_interval = {hold_interval}",
            "",
            "[[neighbors]]",
            'address = "127.0.0.1:179"',
            f"peer_as = {peer_as}",
            "passive = true",
            "",
        ]
    )
    path.write_text(config, encoding="utf-8")
