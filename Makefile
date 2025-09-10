BIN_NAME=medbook-bookingservice

build:
	cargo build

run: ./target/debug/$(BIN_NAME)