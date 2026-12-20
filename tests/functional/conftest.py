import pytest

from lib.config import free_loopback_port, write_passive_config
from lib.daemon import BINARY, BgpdDaemon


@pytest.fixture
def daemon(tmp_path, request):
    if not BINARY.is_file():
        pytest.fail(f"bgpd binary not found at {BINARY}; run `make build` first")

    listen_port = free_loopback_port()
    config_path = tmp_path / "router.toml"
    log_path = tmp_path / "bgpd.log"
    write_passive_config(config_path, listen_port)

    running_daemon = BgpdDaemon(config_path, log_path, listen_port)
    request.node.bgpd_daemon = running_daemon
    try:
        yield running_daemon
    finally:
        running_daemon.stop()


@pytest.fixture
def peer_socket(daemon):
    peer = daemon.connect()
    try:
        yield peer
    finally:
        peer.close()


@pytest.hookimpl(hookwrapper=True)
def pytest_runtest_makereport(item, call):
    outcome = yield
    report = outcome.get_result()
    if report.failed:
        running_daemon = getattr(item, "bgpd_daemon", None)
        if running_daemon is not None:
            report.sections.append(("bgpd daemon log", running_daemon.read_logs()))
