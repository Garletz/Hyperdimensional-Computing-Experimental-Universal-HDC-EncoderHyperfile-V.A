# 🔬 Hyperdimensional computing - Hyperfile V.A - Universal HDC File Encoder

> **EXPERIMENTAL PROJECT** - This is a research prototype exploring Hyperdimensional Computing (HDC) for universal file encoding. The system is currently in early development and has significant limitations.

## Vision

Create a universal file encoding system that converts ANY file type to hexadecimal tokens, encodes them using HDC (Hyperdimensional Computing), and enables perfect binary reconstruction.

## Core Innovation

Instead of semantic word tokenization, use hexadecimal byte tokenization for universal file support:
- Text files → Hex → HDC → Reconstruction
- Images → Hex → HDC → Reconstruction  
- Videos → Hex → HDC → Reconstruction
- Executables → Hex → HDC → Reconstruction
- ANY file format → Hex → HDC → Reconstruction

## Current Limitations (Experimental Phase)

### **Critical Issues**
- **Repetition Problem**: Hex token repetitions cause reconstruction failures
- **No Real Compression**: Current system expands files 120:1 (vs ZIP 0.3:1)
- **Limited Accuracy**: Reconstruction accuracy drops with repeated patterns
- **Performance Issues**: Memory usage scales poorly with file size

### **Known Technical Challenges**
- Bundling destroys positional information for repeated tokens
- Position vector interference creates reconstruction ambiguity  
- Fixed similarity thresholds don't adapt to context
- No pattern recognition for common file headers

##  Technical Specifications

### Dictionary Design
- **Size**: 256 hex tokens (00 to FF)
- **Vectors**: 10,000-dimensional bipolar (±1)
- **Seed**: Deterministic for reproducibility
- **Storage**: Ultra-compact (256 × 10KB = 2.5MB total)

### Pipeline Architecture
```
File Input → Hex Conversion → Tokenization → HDC Encoding → Vector Storage
Vector Loading → HDC Unbinding → Hex Reconstruction → Binary Output → File Restoration
```

### Encoding Process
1. **File → Hex**: Read binary file, convert to hex string
2. **Tokenization**: Split hex string into byte tokens ["25", "50", "44", "46"]
3. **HDC Encoding**: 
   - Content vector (bundling of all hex tokens)
   - Position vector (bundling of position vectors)
   - Pair vectors (hex_token * position for each token)
4. **Storage**: Save content.npy, position.npy, pairs.npy

##  Technology Stack

- **Frontend**: React 19.1.1 + TypeScript + Vite
- **Backend**: Rust + Tauri 2.x
- **HDC Framework**: Custom implementation (10K dimensions)
- **Storage**: NumPy binary format (.npy)
- **UI**: Modern dark theme with drag & drop

##  Prerequisites

- [Node.js](https://nodejs.org/) (version 16 or higher)
- [Rust](https://rustup.rs/) (latest stable version)
- [Tauri CLI](https://tauri.app/v1/guides/getting-started/setup/)

##  Development

To launch the application in development mode:

```bash
npm run tauri dev
```

This command will:
- Start the Vite development server
- Compile the Rust code
- Open the application in a native window

##  Build

To create a distributable executable:

```bash
npm run tauri build
```

The executable will be generated in the `src-tauri/target/release/` folder.

##  Project Structure

```
hyperfile-v.a/
├── src/                    # TypeScript frontend code
│   ├── main.tsx           # TypeScript entry point
│   ├── styles/            # CSS styles
│   └── components/        # React components
├── src-tauri/             # Rust backend code
│   ├── src/
│   │   ├── main.rs        # Rust entry point
│   │   ├── hdc/           # HDC algorithm implementation
│   │   ├── file_processing/ # File conversion utilities
│   │   └── storage/       # NumPy file management
│   ├── Cargo.toml         # Rust dependencies
│   └── tauri.conf.json    # Tauri configuration
├── index.html             # Main HTML page
├── package.json           # Node.js dependencies
├── vite.config.ts         # Vite configuration
└── tsconfig.json          # TypeScript configuration
```

## How It Works

1. **Frontend (TypeScript)**: User interface built with HTML, CSS and TypeScript
2. **Backend (Rust)**: Business logic handled by Rust for optimal performance
3. **Tauri**: Enables communication between frontend and backend via commands
4. **Native compilation**: Application can be compiled to native executable for each platform

##  Interface

The application features:
- Modern dark theme UI with drag & drop file handling
- Real-time progress tracking during encoding
- Hex viewer with ASCII preview
- Dual-mode: Encoding and reconstruction tabs
- File download manager for generated .npy files

##  Resources

- [Tauri Documentation](https://tauri.app/v1/guides/)
- [Rust Guide](https://doc.rust-lang.org/book/)
- [TypeScript Documentation](https://www.typescriptlang.org/docs/)
- [Hyperdimensional Computing Research](https://en.wikipedia.org/wiki/Hyperdimensional_computing)

##  Future Development

This experimental project can be extended with:
- Advanced HDC algorithms (DPQ-HDC, MiniRocket-HDC, Factor-HDC)
- Pattern recognition for common file types
- Multi-byte tokenization strategies
- Real compression algorithms
- Distributed storage support




ISC

---

**⚠️ EXPERIMENTAL WARNING**: This project is for research purposes only. The current implementation has significant limitations and should not be used for production file compression or storage.
