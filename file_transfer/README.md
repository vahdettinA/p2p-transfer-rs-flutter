# Rust + Flutter P2P File Transfer

This project consists of two parts:
1. `native`: The Rust library handling Peer Discovery (UDP) and File Transfer (TCP).
2. `ui`: The Flutter application for the user interface.

## Structure
- **native/**: Contains the Rust code.
  - `src/discovery.rs`: Handles finding peers on the local network.
  - `src/transfer.rs`: Handles sending/receiving files.
- **ui/**: Contains the Flutter code.
  - `lib/src/features/home`: Main screen displaying peers.
  - `lib/src/shared/native_repository.dart`: Interface to communicating with Rust.

## Next Steps
To fully link the Rust code with Flutter, we recommend using `flutter_rust_bridge`.
1. Install `flutter_rust_bridge_codegen`.
2. Configure the bridge in `native/Cargo.toml` and `ui/pubspec.yaml`.
3. Generate the bindings.
4. Replace `MockNativeRepository` with the generated Rust implementation.

Currently, the UI uses a `MockNativeRepository` to demonstrate the sleek interface and interaction flow.
