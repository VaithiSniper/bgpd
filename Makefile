SERVER_CONFIG_PATH="examples/configs/server.toml"
CLIENT_CONFIG_PATH="examples/configs/client.toml"
DEFAULT_LOG_LEVEL = 3
PYTHON ?= python3
FUNCTIONAL_TEST_HTML_REPORT="tests/functional/functional-report.html"

.PHONY: build server client test-functional

build:
	cargo build

server: build
	cargo run -- $(SERVER_CONFIG_PATH) $(DEFAULT_LOG_LEVEL)

client: build
	cargo run -- $(CLIENT_CONFIG_PATH) $(DEFAULT_LOG_LEVEL)

test-functional: build
	$(PYTHON) -m pytest tests/functional -v

lint-functional:
	$(PYTHON) -m ruff check tests/functional
	$(PYTHON) -m ruff format tests/functional

test-functional-html-report: test-functional
	$(PYTHON) -m pytest tests/functional --html=$(FUNCTIONAL_TEST_HTML_REPORT) --self-contained-html