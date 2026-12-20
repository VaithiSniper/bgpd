# bgpd

A minimal BGP daemon written in Rust.

## Configuration

Router and neighbor settings are defined in TOML. See the [server](examples/configs/server.toml)
and [client](examples/configs/client.toml) examples.

## Usage

The binary takes a configuration path followed by a numeric log level:

```sh
bgpd <CONFIG_PATH> <LOG_LEVEL>
```

For example:

```sh
cargo run -- examples/configs/server.toml 3
```

## Building and Running

Requirements: Rust (edition 2024) and Cargo.

```sh
make build
```

To run the loopback examples, start the passive server first, then the active
client in another terminal:

```sh
make server
# In another terminal:
make client
```

## Testing

Functional tests require Python 3 and pytest. See the [functional test guide](tests/functional/README.md)
for setup details. Run them from the project root with:

```sh
python3 -m venv .venv-functional
.venv-functional/bin/python -m pip install -r tests/functional/requirements.txt
make test-functional PYTHON=.venv-functional/bin/python
```

To generate a self-contained HTML report:

```sh
make test-functional-html-report PYTHON=.venv-functional/bin/python
```

## Roadmap

- Improve TCP framing and malformed-message validation tests.
- Strengthen session lifecycle and timer behavior.
- Implement IPv4 unicast UPDATE handling, then an in-memory RIB and best-path selection.
- Consider capabilities, configuration reload, IPv6, and BGP unnumbered later.

