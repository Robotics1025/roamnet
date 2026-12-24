import 'package:flutter/material.dart';
import 'screens/home_screen.dart';
import 'screens/splash_screen.dart';
import 'screens/welcome_screen.dart';
import 'services/api_client.dart';

void main() {
  runApp(const RoamnetMobileApp());
}

class RoamnetMobileApp extends StatefulWidget {
  const RoamnetMobileApp({super.key, this.api});

  final RoamnetApi? api;

  @override
  State<RoamnetMobileApp> createState() => _RoamnetMobileAppState();
}

class _RoamnetMobileAppState extends State<RoamnetMobileApp> {
  final _navigatorKey = GlobalKey<NavigatorState>();
  late final RoamnetApi _api = widget.api ?? RoamnetApi();
  bool _signedIn = false;

  void _handleAuthenticated() {
    setState(() => _signedIn = true);
    _navigatorKey.currentState?.pushAndRemoveUntil(
      MaterialPageRoute<void>(
        builder: (_) => HomeScreen(
          api: _api,
          onSignedOut: _handleSignedOut,
        ),
      ),
      (_) => false,
    );
  }

  void _handleSignedOut() {
    _api.signOut();
    setState(() => _signedIn = false);
    _navigatorKey.currentState?.pushAndRemoveUntil(
      MaterialPageRoute<void>(
        builder: (_) => WelcomeScreen(
          api: _api,
          onAuthenticated: _handleAuthenticated,
        ),
      ),
      (_) => false,
    );
  }

  @override
  Widget build(BuildContext context) {
    const seed = Color(0xFFE95420);
    return MaterialApp(
      navigatorKey: _navigatorKey,
      title: 'Roamnet',
      debugShowCheckedModeBanner: false,
      themeMode: ThemeMode.light,
      theme: ThemeData(
        scaffoldBackgroundColor: Colors.white,
        colorScheme: ColorScheme.fromSeed(
          seedColor: seed,
          brightness: Brightness.light,
          primary: seed,
          surface: Colors.white,
        ),
        useMaterial3: true,
        inputDecorationTheme: InputDecorationTheme(
          filled: true,
          fillColor: const Color(0xFFFAF7F5),
          border: OutlineInputBorder(borderRadius: BorderRadius.circular(14)),
          enabledBorder: OutlineInputBorder(
            borderRadius: BorderRadius.circular(14),
            borderSide: const BorderSide(color: Color(0xFFE7DFD9)),
          ),
          focusedBorder: OutlineInputBorder(
            borderRadius: BorderRadius.circular(14),
            borderSide: const BorderSide(color: Color(0xFFE95420), width: 1.5),
          ),
        ),
      ),
      darkTheme: ThemeData(
        scaffoldBackgroundColor: const Color(0xFF0F0D0C),
        colorScheme: ColorScheme.fromSeed(
          seedColor: seed,
          brightness: Brightness.dark,
          primary: seed,
          surface: const Color(0xFF1A1512),
        ),
        useMaterial3: true,
        inputDecorationTheme: InputDecorationTheme(
          filled: true,
          fillColor: const Color(0xFF1A1512),
          border: OutlineInputBorder(borderRadius: BorderRadius.circular(14)),
          enabledBorder: OutlineInputBorder(
            borderRadius: BorderRadius.circular(14),
            borderSide: BorderSide(color: Colors.white.withValues(alpha: 0.12)),
          ),
          focusedBorder: OutlineInputBorder(
            borderRadius: BorderRadius.circular(14),
            borderSide: const BorderSide(color: Color(0xFFE95420), width: 1.5),
          ),
        ),
      ),
      home: _signedIn
          ? HomeScreen(
              api: _api,
              onSignedOut: _handleSignedOut,
            )
          : SplashScreen(
              api: _api,
              onAuthenticated: _handleAuthenticated,
            ),
    );
  }
}
