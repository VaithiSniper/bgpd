# Functional tests

These tests exercise the built `bgpd` executable as a process and communicate
with it over a real TCP socket. They check that the main pieces work together,
complementing fast Rust unit tests for individual modules. The tests use pytest
and Python's standard library for process and socket operations.

## Prerequisites

- Rust and Cargo, to build `bgpd`.
- Python 3 and pytest.
- Ruff, for functional-test linting and formatting (included in the
  requirements).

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

Run the Rust unit tests separately with `cargo test` from the project root.

## Linting and formatting

Run Ruff on the functional tests with:

```sh
make lint-functional PYTHON=.venv-functional/bin/python
```

This target runs `ruff check` and then `ruff format`; formatting is applied to
the files in place. Review the resulting diff before committing.

## HTML report

Install the optional `pytest-html` plugin into the virtual environment:

```sh
.venv-functional/bin/python -m pip install pytest-html
```

Then generate the self-contained report with:

```sh
make test-functional-html-report PYTHON=.venv-functional/bin/python
```

The report is written to `tests/functional/functional-report.html`. This target
depends on `test-functional`, so the suite runs once before the report run and
then runs a second time to produce the report.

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

Rust unit tests cover the frame reader assembling a message across short reads,
reading one frame at a time, rejecting a truncated OPEN, FSM handshake
ordering, and timer negotiation.

`test_bgp_peer.py` acts as a small independent BGP peer. Its cases cover:

- The OPEN/KEEPALIVE handshake, with the peer KEEPALIVE sent sequentially or in
  the same write as OPEN. Both cases check the daemon's OPEN fields and wire
  length, its header-only KEEPALIVE, and the transition to `Established`.
- Accepting a new session on the same daemon after the first peer disconnects.
- Hold timer expiry: the daemon sends a Hold Timer Expired NOTIFICATION and
  closes the TCP connection.

The back-to-back case does not guarantee that TCP delivers both messages in one
read. Deterministic short-read and frame-boundary behavior is covered by Rust
unit tests; these tests do not yet cover malformed-message validation, UPDATE
processing, route selection, or interoperability with a full BGP
implementation.