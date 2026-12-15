help:
	@awk -F ':|##' '/^[^\t].+:.*##/ { printf "\033[36mmake %-28s\033[0m -%s\n", $$1, $$NF }' $(MAKEFILE_LIST) | sort

.PHONY: build
build: .build ## run 'cargo build'

.PHONY: run
run: .run ## run 'cargo run

#----------------------

.build:
	cargo build

.run:
	cargo run

