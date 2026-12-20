# Functional tests

These tests exercise the built `bgpd` executable as a process and communicate
with it over a real TCP socket. They check that the main pieces work together,
complementing fast Rust unit tests for individual modules. The tests use pytest
and Python's standard library for process and socket operations.

## Prerequisites

- Rust and Cargo, to build `bgpd`.
- Python 3 and pytest.

Create an isolated environment in the project root and install the test
dependency:

```sh
python3 -m venv .venv-functional
.venv-functional/bin/python -m pip install -r tests/functional/requirements.txt
```

## Running

From the project root:

```sh
make build
make test-functional PYTHON=.venv-functional/bin/python
```

`make test-functional` depends on `build`, so it builds the debug binary before
running pytest. `PYTHON` defaults to `python3`; pass the virtual-environment
interpreter as above to use the isolated pytest installation.

## Reusing the test support

- `lib/config.py` writes a passive loopback router config and chooses an available
  port.
- `lib/daemon.py` starts and stops the process, connects to it with bounded retries,
  waits for log messages, and reads captured logs.
- `lib/bgp.py` builds simple BGP frames and reads complete frames from a socket.
- `conftest.py` exposes `daemon` and `peer_socket` as function-scoped fixtures.
  Each test gets a fresh process and socket; pytest tears them down after that
  test, including when an assertion fails. On test failure, the daemon log is
  included in pytest's failure output.

Fixtures are setup values declared as test-function parameters. For example,
pytest sees `peer_socket` in the handshake test signature, runs the fixture,
and injects its yielded socket. The `peer_socket` fixture depends on `daemon`,
so pytest creates the daemon first and closes the socket before stopping it.

The handshake is parametrized to run with the peer KEEPALIVE sent either after
the OPEN response (`sequential`) or in the same send as the OPEN (`back-to-back`).
Parametrization runs the same test body once per case; one write does not
guarantee that TCP delivers the bytes in one read, so this is not deterministic
fragmentation coverage.

To run just one case after building:

```sh
.venv-functional/bin/python -m pytest tests/functional/test_bgp_peer.py -k back-to-back -vv
```

## Current coverage

`test_bgp_peer.py` acts as a small independent BGP peer. It checks the daemon's
returned OPEN fields and declared wire length, checks that the KEEPALIVE is
exactly the 19-byte BGP header, and checks the daemon log for the transition to
`Established`.

This is an initial handshake smoke test. It does not yet test deterministic
TCP fragmentation/coalescing, malformed messages, UPDATE processing, route
selection, or interoperability with another full BGP implementation.