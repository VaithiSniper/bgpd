import socket
import subprocess
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
BINARY = ROOT / "target" / "debug" / "bgpd"


class BgpdDaemon:
    def __init__(self, config_path: Path, log_path: Path, listen_port: int):
        self.listen_port = listen_port
        self.log_path = log_path
        self.log_file = log_path.open("w", encoding="utf-8")
        try:
            self.process = subprocess.Popen(
                [str(BINARY), str(config_path), "3"],
                cwd=ROOT,
                stdout=self.log_file,
                stderr=subprocess.STDOUT,
            )
        except Exception:
            self.log_file.close()
            raise

    def connect(self):
        deadline = time.monotonic() + 5
        last_error = None
        while time.monotonic() < deadline:
            if self.process.poll() is not None:
                raise AssertionError(
                    f"bgpd exited with status {self.process.returncode}:\n{self.read_logs()}"
                )
            try:
                peer = socket.create_connection(
                    ("127.0.0.1", self.listen_port), timeout=0.25
                )
                peer.settimeout(5)
                return peer
            except OSError as error:
                last_error = error
                time.sleep(0.05)
        raise AssertionError(f"could not connect to bgpd: {last_error}")

    def wait_for_log(
        self, expected_text: str, timeout: float = 5, start_offset: int = 0
    ) -> tuple[int, int]:
        deadline = time.monotonic() + timeout
        while time.monotonic() < deadline:
            found_pos = self.read_logs().find(expected_text, start_offset)
            if found_pos != -1:
                return found_pos, found_pos + len(expected_text)
            if self.process.poll() is not None:
                break
            time.sleep(0.05)
        raise AssertionError(f"bgpd did not log {expected_text!r}")

    def read_logs(self):
        if not self.log_file.closed:
            self.log_file.flush()
        return self.log_path.read_text(encoding="utf-8")

    def stop(self):
        if self.process.poll() is None:
            self.process.terminate()
            try:
                self.process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                self.process.kill()
                self.process.wait(timeout=5)
        if not self.log_file.closed:
            self.log_file.close()
