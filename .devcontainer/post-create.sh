#!/bin/bash
set -e

echo "Setting up Drive Launcher development environment..."

# Install Node dependencies if package.json exists
if [ -f "package.json" ]; then
    echo "Installing Node.js dependencies..."
    npm install
fi

echo "Development environment ready!"
echo ""
echo "Quick start commands:"
echo "  npm run tauri dev     - Start development server"
echo "  npm run tauri build   - Build for current platform"
