# dirs
CAR = $(HOME)/.cargo

# tool
CARGO = $(CAR)/bin/cargo

# all
.PHONY: all run
all:
	cargo build
run:
	cargo run

# doc
.PHONY: sync
sync:

# install
.PHONY: install update
install: $(CARGO)
	$(MAKE) update
update:
	sudo apt update
	sudo apt install -uy `cat apt.Debian`

$(CARGO):
	curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
	cargo install cargo-watch
