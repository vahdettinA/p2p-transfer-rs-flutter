import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:ui/src/rust/model.dart';
import 'native_repository.dart';

final nativeRepositoryProvider = Provider<NativeRepository>((ref) {
  final repo = RealNativeRepository();
  repo.init(); // Fire and forget init logic or await in main?
  // Ideally, we await it. But for now, let's just start it.
  return repo;
});

final peersProvider = StreamProvider<List<Peer>>((ref) {
  final repo = ref.watch(nativeRepositoryProvider);
  return repo.getPeersStream();
});
