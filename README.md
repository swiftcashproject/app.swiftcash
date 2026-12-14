# SwiftCash App / Wallet

The SwiftCash App is a **100% non-custodial wallet** for interacting with the SwiftCash network.

Your private keys are generated and stored locally and **never leave your device**. The application does not transmit your private keys to any server. You remain in full control of your funds.

## Desktop App Downloads

Pre-built desktop packages are published on the [SwiftCash Releases page](https://github.com/swiftcashproject/app.swiftcash/releases):

- **Windows:** `.exe` installer (NSIS)
- **macOS:** `.dmg` disk image for Apple Silicon (`aarch64`) and Intel (`x86_64`)
- **Linux:** `.AppImage` and `.deb` packages

### macOS Note (Unsigned / Un-notarized Builds)

If a downloaded macOS `.dmg` is not notarized by Apple, macOS Gatekeeper may block opening it on first launch. After moving `SwiftCash.app` to **Applications**, you can allow it in **System Settings > Privacy & Security** or run `xattr -cr /Applications/SwiftCash.app` in Terminal.

### Verify Build Attestations

GitHub Actions generates build provenance attestations for release artifacts built from this repository so you can verify that a downloaded file was built by this repository's workflow rather than modified afterwards.

1. Install the **GitHub CLI (`gh`)** if you do not already have it installed:
   - **Windows:** `winget install --id GitHub.cli`
   - **macOS:** `brew install gh`
   - **Linux (Ubuntu/Debian):** `sudo apt install gh`
2. Open a terminal in the folder containing your downloaded installer or package and run:

```bash
gh attestation verify <path-to-downloaded-file> --repo swiftcashproject/app.swiftcash
```

For example:

```bash
gh attestation verify swiftcash_1.0.7_amd64.deb --repo swiftcashproject/app.swiftcash
```

If verification succeeds, `gh` confirms the file's provenance against `swiftcashproject/app.swiftcash`.

---

## Run as a Local Web App

You can also download the source code and run the application locally using a simple HTTP web server.

No Node.js, npm, build tools, or project dependencies are required. All you need is Python (recommended) or another web server.

## Requirements

- Python 3 (recommended), or any other HTTP web server.
- A modern web browser (Chrome, Firefox, Edge, Safari, etc.).

**No installation of project dependencies is necessary.** There is no need to run `npm install`, `npm build`, or any other build command.

## Download the source code

You can download the project in either of the following ways.

### Option 1: Download ZIP

1. Open this GitHub repository.
2. Click the green **Code** button.
3. Select **Download ZIP**.
4. Extract the downloaded ZIP file to a folder on your computer.

### Option 2: Clone using Git

If you have Git installed, open Command Prompt or a terminal and run:

```bash
git clone https://github.com/swiftcashproject/app.swiftcash.git
```

This downloads the repository into a folder named `app.swiftcash`.

### Installing Git (if not already installed)

Git is optional. You only need it if you want to clone the repository or update your local copy using Git. Downloading the ZIP file does not require Git.

**Windows (Command Prompt):**

```cmd
winget install --id Git.Git -e
```

**Linux (Ubuntu/Debian):**

```bash
sudo apt update
sudo apt install git
```

**macOS:**

```bash
xcode-select --install
```

Alternatively, you can install Git using Homebrew:

```bash
brew install git
```

After installation, open a new terminal and verify:

```bash
git --version
```

## Install Python (if not already installed)

Python 3 is recommended because it includes a simple HTTP server that requires no additional packages.

**Windows (Command Prompt):**

```cmd
winget install --id Python.Python.3.14 -e
```

**Linux (Ubuntu/Debian):**

```bash
sudo apt update
sudo apt install python3
```

**macOS:**

If you have Homebrew installed:

```bash
brew install python
```

Alternatively, download the installer from the official Python website:

[https://www.python.org/downloads/](https://www.python.org/downloads/)

After installation, open a new terminal and verify:

Windows:

```cmd
py --version
```

Linux/macOS:

```bash
python3 --version
```

## Run locally

The application needs to be served over HTTP rather than opened directly as a local file (`file://`). Python provides a simple built-in web server that works without installing additional packages.

First, open Command Prompt or a terminal in the project directory (the folder containing the application's main files).

### Windows

1. Open the project folder in File Explorer.
2. Click the address bar, type `cmd`, and press Enter. This opens Command Prompt directly in that folder.
3. Start the web server:

```cmd
py -m http.server 8000
```

If the `py` command is unavailable, try:

```cmd
python -m http.server 8000
```

### Linux

1. Open a terminal.
2. Navigate to the project directory:

```bash
cd path/to/app.swiftcash
```

3. Start the web server:

```bash
python3 -m http.server 8000
```

### macOS

1. Open Terminal.
2. Navigate to the project directory:

```bash
cd path/to/app.swiftcash
```

3. Start the web server:

```bash
python3 -m http.server 8000
```

## Open the application

Once the server is running, open your web browser and visit:

**http://localhost:8000**

The application should now be accessible locally.

To stop the server, return to the terminal and press **Ctrl + C**.

## Troubleshooting

**Python command not found**

Make sure Python 3 is installed and available in your system's PATH. On Windows, try `py` instead of `python`. On Linux and macOS, try `python3`.

**Port 8000 is already in use**

You can use a different port, for example:

```bash
python -m http.server 8080
```

Then open http://localhost:8080 instead.

**Application does not load correctly**

- Make sure you started the web server from the project's root directory (the directory containing the application's main files).
- Access the application through `http://localhost:8000`, not by opening the HTML file directly.
- Check your browser's developer console for any loading errors.

## Security and privacy

SwiftCash is designed as a **100% non-custodial wallet**:

- Your private keys remain in your browser.
- Private keys are never uploaded to or stored on a remote server.
- Transactions are signed locally in your browser.
- You retain full control over your wallet and funds.

Running the application locally allows you to serve the wallet directly from your own computer rather than relying on the hosted application.

**Important:** Always download the source code from the official SwiftCash repository and keep your private keys and recovery phrases secure. Never share them with anyone.

## Notes

- The local web server is only needed to serve the application files. It does not run a backend or require a database.
- No project-specific installation, compilation, or build process is required.
- The application runs directly in your browser.
- An internet connection may still be required for blockchain network interactions and externally hosted resources.