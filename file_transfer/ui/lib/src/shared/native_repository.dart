import 'package:ui/src/rust/model.dart';

import '../rust/api.dart';

abstract class NativeRepository {
  Future<void> init();
  Stream<List<Peer>> getPeersStream();
  Future<void> sendFile(String ip, String path);
}

class RealNativeRepository implements NativeRepository {
  @override
  Future<void> init() async {
    // Services are started in main.dart
  }

  @override
  Stream<List<Peer>> getPeersStream() async* {
    yield [];
    while (true) {
      // Poll every 1 second
      await Future.delayed(const Duration(seconds: 1));
      try {
        final peers = await getDiscoveredPeers();
        yield peers;
      } catch (e) {
        // ignore errors during poll
      }
    }
  }

  @override
  Future<void> sendFile(String ip, String path) async {
    await transferFile(ip: ip, path: path);
  }
}
