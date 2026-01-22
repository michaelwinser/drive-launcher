DOCKER_IMAGE := drive-launcher-dev
DOCKER_RUN := docker run --rm -v "$(PWD):/workspace" -w /workspace $(DOCKER_IMAGE)

.PHONY: help build-image install build clean shell

help:
	@echo "Drive Launcher - Build Commands"
	@echo ""
	@echo "  make build-image   Build the Docker development container"
	@echo "  make install       Install Node.js dependencies"
	@echo "  make build         Build for Linux (runs in container)"
	@echo "  make shell         Open a shell in the container"
	@echo "  make clean         Remove build artifacts"
	@echo ""
	@echo "Note: For Windows builds, build natively on Windows or use GitHub Actions."

build-image:
	docker build -t $(DOCKER_IMAGE) .devcontainer/

install: build-image
	$(DOCKER_RUN) npm install

build: install
	$(DOCKER_RUN) bash -c "source ~/.cargo/env && npm run tauri build"

shell: build-image
	docker run --rm -it -v "$(PWD):/workspace" -w /workspace $(DOCKER_IMAGE) bash

clean:
	rm -rf node_modules
	rm -rf src-tauri/target
	rm -rf dist
