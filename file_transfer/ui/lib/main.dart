import 'dart:io';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:path_provider/path_provider.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:ui/src/features/main_layout.dart';
import 'package:ui/src/rust/frb_generated.dart';
import 'package:ui/src/rust/api.dart'; // import api
import 'src/shared/theme.dart';
import 'package:permission_handler/permission_handler.dart';
import 'package:device_info_plus/device_info_plus.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();

  // Request Permissions
  await _requestPermissions();

  // Load Preferences
  final prefs = await SharedPreferences.getInstance();
  String? downloadPath = prefs.getString('download_path');

  // Default Path if not set
  if (downloadPath == null) {
    Directory? downloadsDir;
    if (Platform.isWindows || Platform.isLinux || Platform.isMacOS) {
      downloadsDir = await getDownloadsDirectory();
    } else {
      downloadsDir = await getExternalStorageDirectory(); // Android
    }
    downloadPath = downloadsDir?.path ?? ".";
    await prefs.setString('download_path', downloadPath);
  }

  // Get actual device name (not user-configurable)
  String deviceName = await _getDeviceName();

  try {
    // Initialize Rust Backend (Core)
    await RustLib.init();

    // Start Services with config
    final result = await startServices(
      downloadPath: downloadPath,
      nickname: deviceName,
    ).timeout(const Duration(seconds: 5));

    debugPrint("Service started: $result");
  } catch (e) {
    debugPrint("Initialization Error: $e");
    // Continue layout even if rust fails, to show UI
  }

  runApp(const ProviderScope(child: App()));
}

class App extends StatelessWidget {
  const App({super.key});

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      debugShowCheckedModeBanner: false,
      title: 'Antigravity Drop',
      theme: AppTheme.darkTheme,
      home: const MainLayout(),
    );
  }
}

Future<void> _requestPermissions() async {
  if (Platform.isAndroid || Platform.isIOS) {
    // Request all necessary permissions for file transfer and discovery
    final permissions = [
      Permission.storage,
      Permission.manageExternalStorage, // For broader access if needed
      Permission.nearbyWifiDevices, // For Android 13+ discovery
      Permission.location, // Required for discovery on Android
    ];

    final statuses = await permissions.request();

    // Log permission statuses for debugging
    statuses.forEach((permission, status) {
      debugPrint('Permission $permission: $status');
    });
  }
}

Future<String> _getDeviceName() async {
  final deviceInfo = DeviceInfoPlugin();

  try {
    if (Platform.isAndroid) {
      final androidInfo = await deviceInfo.androidInfo;
      // Use model name (e.g., "Samsung Galaxy S21", "Pixel 6")
      return androidInfo.model;
    } else if (Platform.isIOS) {
      final iosInfo = await deviceInfo.iosInfo;
      // Use device name (e.g., "John's iPhone")
      return iosInfo.name;
    } else if (Platform.isWindows) {
      final windowsInfo = await deviceInfo.windowsInfo;
      // Use computer name
      return windowsInfo.computerName;
    } else if (Platform.isMacOS) {
      final macInfo = await deviceInfo.macOsInfo;
      // Use computer name
      return macInfo.computerName;
    } else if (Platform.isLinux) {
      final linuxInfo = await deviceInfo.linuxInfo;
      // Use pretty name or hostname
      return linuxInfo.prettyName;
    }
  } catch (e) {
    debugPrint("Error getting device name: $e");
  }

  // Fallback to hostname
  return Platform.localHostname.isNotEmpty
      ? Platform.localHostname
      : "Unknown Device";
}
