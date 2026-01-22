FROM mcr.microsoft.com/devcontainers/base:ubuntu-22.04

# Avoid prompts during package installation
ENV DEBIAN_FRONTEND=noninteractive

# Install Tauri system dependencies for Linux builds
RUN apt-get update && apt-get install -y \
    build-essential \
    curl \
    wget \
    file \
    # Tauri dependencies (for Linux builds)
    libwebkit2gtk-4.1-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev \
    patchelf \
    libssl-dev \
    libgtk-3-dev \
    # SQLite development
    libsqlite3-dev \
    && rm -rf /var/lib/apt/lists/*

# Install Rust toolchain
USER vscode
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
ENV PATH="/home/vscode/.cargo/bin:${PATH}"

# Install Tauri CLI
RUN cargo install tauri-cli

USER root
