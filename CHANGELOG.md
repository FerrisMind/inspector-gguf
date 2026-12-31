# Changelog

All notable changes to Inspector GGUF will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

### Changed

### Fixed

## [0.4.0] - 2026-12-31

### Added
- GGUF v1, v2 and v3 support with version-aware header, metadata, array
  and tensor info parsing, covered by unit tests and CLI fixtures.
- Explicit rejection of unsupported GGUF versions and malformed files.

### Changed
- Updated all dependencies to latest versions; disabled default features
  and enabled only required features.
- Optimized release profile for binary size.
- Migrated GUI code to egui/eframe 0.38 and sysinfo 0.40.
- CLI and GUI stream only header/metadata/tensor info; tensor weights are
  never loaded into memory.
- CLI metadata output uses deterministic sorted key order.
- Improved GUI drag-and-drop zone layout and widened the sidebar so button
  labels do not wrap.

### Fixed
- Fixed build failure with markdown2pdf 0.1.9+ (`parse_into_file` now
  receives the optional font config argument) (#1).
- Fixed panic when truncating UTF-8 byte arrays at a non-char boundary.
- Fixed array formatting for empty arrays, short arrays (no trailing
  ellipsis), and full numeric tokenizer arrays.
- Fixed stale GUI drag zone clipping/overlap with the Load button.
- Removed unused `tokenizers`, `regex` and `tempfile` dependencies.

## [0.3.0] - 2025-01-16

### Added
- Comprehensive Rust documentation with doctests
- Complete API documentation for all public modules
- Versioning system with CLI tools for version management
- Automated changelog generation and maintenance
- Documentation validation and testing infrastructure
- Module-level documentation for localization and versioning systems

### Changed
- Enhanced documentation coverage to 100% with no warnings
- Improved error type documentation with detailed descriptions
- Refactored module exports with proper documentation
- Updated build system to support documentation generation

### Fixed
- All missing documentation warnings resolved
- Doctest failures in localization and versioning modules
- Documentation build compatibility with docs.rs platform

## [0.2.0] - 2025-10-16

### Added
- Multi-language support with Portuguese (Brazil) README translation
- Comprehensive documentation suite with refactored project structure
- Adaptive UI features for improved responsiveness
- Custom font support in GUI
- Async GGUF loading with performance profiling
- Markdown to PDF conversion capabilities
- Enhanced GUI theme and header design
- Drag-and-drop file loading functionality
- Special viewers for tokenizer data
- Base64 encoding for binary data

### Changed
- Complete GUI refactoring into modular architecture
- GUI elements updated for improved aesthetics and functionality
- Refactored readable_value function with chat template handling
- Updated project dependencies for better compatibility
- Project renamed to inspector-gguf with updated metadata
- Improved error handling and user feedback
- Enhanced localization system with fallback support
- Optimized memory usage for large files
- Better progress tracking for file operations

### Fixed
- Export functionality restored after refactoring
- Memory leaks in file loading operations
- UI responsiveness issues with large datasets
- Translation loading errors
- Cross-platform compatibility issues

## [0.1.0] - 2025-01-16

### Added
- Initial release of Inspector GGUF
- Basic GGUF file parsing and metadata display
- Simple export functionality (CSV, JSON)
- Command-line interface
- Basic GUI with egui framework
- Windows, macOS, and Linux support

### Core Features
- GGUF file loading and parsing using Candle library
- Metadata extraction and display
- Basic export to CSV and JSON formats
- Simple graphical user interface
- Command-line tools for batch processing

### Technical Implementation
- Rust-based implementation for performance and safety
- egui framework for cross-platform GUI
- Candle library for GGUF file parsing
- Structured error handling
- Basic logging and debugging support

---

## Release Notes

### Version 0.1.0 - Initial Release

This is the first public release of Inspector GGUF, providing essential functionality for GGUF file inspection and analysis.

**Key Highlights:**
- **Cross-platform Support**: Works on Windows, macOS, and Linux
- **Dual Interface**: Both GUI and CLI interfaces available
- **GGUF Parsing**: Comprehensive metadata extraction from GGUF files
- **Export Capabilities**: Save metadata in multiple formats
- **Performance**: Efficient handling of large model files

**What's Included:**
- Standalone executables for all major platforms
- Complete source code under MIT license
- Basic documentation and usage examples
- Test suite for core functionality

**Known Limitations:**
- Limited export format options
- Basic UI design
- English-only interface
- No advanced filtering or search capabilities

**Next Steps:**
- Enhanced user interface with modern design
- Multi-language support
- Additional export formats
- Advanced filtering and search
- Performance optimizations

---

## Development Milestones

### Phase 1: Foundation (v0.1.0) ✅
- [x] Core GGUF parsing functionality
- [x] Basic GUI implementation
- [x] Command-line interface
- [x] Cross-platform builds
- [x] Initial documentation

### Phase 2: Enhancement (v0.2.0) ✅
- [x] GUI refactoring and modularization
- [x] Multi-language support
- [x] Enhanced export system
- [x] Responsive UI design
- [x] Comprehensive documentation
- [x] Performance optimizations
- [x] Async loading and profiling integration

### Phase 3: Advanced Features (v0.3.0) 📋
- [ ] Plugin system architecture
- [ ] Database integration for metadata caching
- [ ] Advanced analytics and visualization
- [ ] Cloud integration capabilities
- [ ] Batch processing improvements

### Phase 4: Enterprise Features (v1.0.0) 🎯
- [ ] Enterprise deployment options
- [ ] API for integration
- [ ] Advanced security features
- [ ] Scalability improvements
- [ ] Professional support options

---

## Migration Guide

### Upgrading from v0.1.0 to v0.2.0

**Breaking Changes:**
- None - this release maintains backward compatibility

**New Features:**
- **Multi-language Support**: Interface now available in multiple languages
- **Enhanced Exports**: New PDF export format and improved formatting
- **Responsive Design**: Better support for different screen sizes
- **Drag-and-Drop**: Easier file loading with drag-and-drop support

**Recommended Actions:**
1. **Download** the latest release for your platform
2. **Replace** the old executable with the new version
3. **Explore** the new language settings in the Settings dialog
4. **Try** the new export formats and improved UI

**Configuration Changes:**
- Language preferences are now stored in user configuration
- Export settings are remembered between sessions
- Window size and position are automatically saved

---

## Contributors

### Core Team
- **FerrisMind** - Project creator and lead developer

### Community Contributors
- Documentation improvements and translations
- Bug reports and feature suggestions
- Testing across different platforms and use cases

### Special Thanks
- **Candle Team** - For the excellent GGUF parsing library
- **egui Community** - For the powerful immediate-mode GUI framework
- **Rust Community** - For the amazing ecosystem and tools

---

## Support and Feedback

### Reporting Issues
If you encounter any issues or have suggestions for improvement:

1. **Check** the [FAQ](docs/FAQ.md) for common solutions
2. **Search** existing [GitHub Issues](https://github.com/FerrisMind/inspector-gguf/issues)
3. **Create** a new issue with detailed information
4. **Join** [GitHub Discussions](https://github.com/FerrisMind/inspector-gguf/discussions) for community support

### Feature Requests
We welcome feature requests and suggestions:

1. **Review** the [roadmap](https://github.com/FerrisMind/inspector-gguf/projects) for planned features
2. **Search** existing feature requests
3. **Create** a new issue with the "enhancement" label
4. **Participate** in discussions about proposed features

### Contributing
Interested in contributing to Inspector GGUF?

1. **Read** the [Contributing Guide](CONTRIBUTING.md)
2. **Check** the [good first issue](https://github.com/FerrisMind/inspector-gguf/labels/good%20first%20issue) label
3. **Join** the development discussions
4. **Submit** pull requests with improvements

---

*This changelog is maintained by the Inspector GGUF development team and community contributors.*