import 'package:flutter/material.dart';
import 'package:google_fonts/google_fonts.dart';

class AppTheme {
  static final darkTheme = ThemeData(
    useMaterial3: true,
    brightness: Brightness.dark,
    colorScheme: ColorScheme.fromSeed(
      seedColor: const Color(0xFF6366F1), // Indigo
      brightness: Brightness.dark,
      surface: const Color(0xFF0F172A), // Slate 900
      onSurface: const Color(0xFFF1F5F9), // Slate 100
      primary: const Color(0xFF6366F1),
      secondary: const Color(0xFF10B981), // Emerald
    ),
    scaffoldBackgroundColor: const Color(0xFF020617),
    textTheme: GoogleFonts.interTextTheme(
      ThemeData.dark().textTheme,
    ).apply(bodyColor: const Color(0xFFE2E8F0), displayColor: Colors.white),
    cardTheme: CardThemeData(
      color: const Color(0xB31E293B), // Slate 800 with ~0.7 opacity
      elevation: 0,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(20),
        side: const BorderSide(color: Color(0x1AFFFFFF), width: 1),
      ),
    ),
    appBarTheme: const AppBarTheme(
      backgroundColor: Colors.transparent,
      elevation: 0,
      centerTitle: true,
    ),
  );
}
