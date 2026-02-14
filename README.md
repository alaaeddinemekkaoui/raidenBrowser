# Raiden Browser

A modern, lightweight web browser built with Rust and Tauri. Featuring a clean architecture with a Rust backend (the "Brain") and an HTML/CSS/JavaScript frontend (the "Face").

## Architecture

### raiden-backend/
The core application logic written in Rust:
- **core/** - Browser engine, tab management, navigation, settings, protocol handler
- **commands/** - Tauri IPC command handlers (bridge between frontend and backend)
- **storage/** - Local persistence (history, bookmarks, cookies)
- **network/** - Network utilities (DNS, HTTP client, user agent)
- **utils/** - Logging and utility functions

### raiden-frontend/
The user interface written with HTML/CSS/JavaScript:
- **src/main.ts** - Main application logic and Tauri IPC integration
- **src/components/** - UI components (AddressBar, Tabs, Toolbar, BrowserView)
- **src/pages/** - Special pages (Home, Settings, About)
- **src/styles/main.css** - Global styling with dark/light theme support

### assets/
Browser assets (icons, images, etc.)

### tests/
Application tests and test utilities

## Prerequisites

- Rust 1.70+ (install from https://rustup.rs/)
- Node.js 16+ and npm
- Tauri CLI

## Setup

### 1. Install Tauri CLI (optional but recommended)
```bash
npm install -g @tauri-apps/cli
```

### 2. Install Dependencies

**Backend:**
```bash
cd raiden-backend
cargo build
```

**Frontend:**
```bash
cd raiden-frontend
npm install
```

## Development

### Start Development Server

In the backend directory:
```bash
cd raiden-backend
cargo tauri dev
```

This will:
1. Start the dev server for the frontend (localhost:5173)
2. Start the Tauri application with hot reload
3. Open the browser window automatically

### Alternative: Manual Development

**Terminal 1 - Frontend:**
```bash
cd raiden-frontend
npm run dev
```

**Terminal 2 - Backend:**
```bash
cd raiden-backend
cargo tauri dev
```

## Building for Production

### Build Everything
```bash
cd raiden-backend
cargo tauri build
```

This will:
1. Build the frontend with optimizations
2. Build the Rust backend
3. Create platform-specific installers in `raiden-backend/src-tauri/target/release/bundle/`

### Build Frontend Only
```bash
cd raiden-frontend
npm run build
# Output goes to raiden-frontend/dist/
```

## Project Structure

```
Browser/
├── raiden-backend/          # Rust backend (Brain)
│   ├── src/
│   │   ├── main.rs         # App entry point
│   │   ├── core/           # Core browser functionality
│   │   ├── commands/       # Tauri IPC handlers
│   │   ├── storage/        # Data persistence
│   │   ├── network/        # Network utilities
│   │   └── utils/          # Helper functions
│   ├── Cargo.toml          # Rust dependencies
│   └── tauri.conf.json     # Tauri configuration
│
├── raiden-frontend/         # JavaScript frontend (Face)
│   ├── src/
│   │   ├── main.ts         # Main JS application
│   │   ├── components/     # UI components
│   │   ├── pages/          # Special pages (Home, Settings, About)
│   │   └── styles/         # CSS styling
│   ├── public/             # Static files
│   ├── index.html          # HTML entry point
│   ├── package.json        # NPM dependencies
│   ├── vite.config.ts      # Vite configuration
│   └── tsconfig.json       # TypeScript configuration
│
├── assets/                  # Browser icons and images
├── tests/                   # Test suite
└── README.md               # This file
```

## Features

- ⚡ **Lightning Fast** - Built with Rust for maximum performance
- 🔒 **Privacy First** - Minimal tracking, local data storage
- 🎨 **Customizable** - Dark and light themes
- 📑 **Tab Management** - Multiple tabs with tab bar
- 🏠 **Home Page** - Custom home page with search
- ⚙️ **Settings** - Persistent user preferences
- 📜 **History** - Browse history with deduplication
- 🔗 **Local Protocol** - raiden:// custom protocol for internal pages

## Configuration

### Settings File
Settings are stored in `data/settings.json`:
- Theme (dark/light)
- Search engine (Google, DuckDuckGo, Bing)
- Startup page
- Font size

### History File
Browsing history in `data/history.json`:
- URL
- Title
- Timestamp
- Visit count

## Keyboard Shortcuts

- **Ctrl+T** - New Tab
- **Ctrl+L** - Focus address bar
- **F5** - Reload page
- **Alt+Left** - Back button
- **Alt+Right** - Forward button

## Technology Stack

### Backend
- **Rust 2021 Edition**
- **Tauri 2.x** - Desktop framework
- **Serde** - JSON serialization
- **Chrono** - DateTime handling
- **Lazy Static** - Global state management

### Frontend
- **TypeScript** - Type-safe JavaScript
- **Vite** - Fast build tool
- **Vanilla CSS** - No framework overhead
- **Tauri API** - Backend communication

### Platform
- **WebView2** - Chromium-based rendering (Windows)
- **WebKit** - Safari rendering (macOS)
- **GTK WebKit** - Rendering (Linux)

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Submit a pull request

## License

Raiden Browser is open source software. See LICENSE file for details.

## Support

For issues, suggestions, or contributions, please visit the GitHub repository.

---

**Built with ❤️ using Rust and open-source software**


