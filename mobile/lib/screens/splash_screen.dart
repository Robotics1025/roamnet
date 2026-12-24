import 'dart:async';
import 'package:flutter/material.dart';
import '../services/api_client.dart';
import '../widgets/roamnet_logo.dart';
import 'welcome_screen.dart';

class SplashScreen extends StatefulWidget {
  const SplashScreen({
    super.key,
    required this.api,
    required this.onAuthenticated,
  });

  final RoamnetApi api;
  final VoidCallback onAuthenticated;

  @override
  State<SplashScreen> createState() => _SplashScreenState();
}

class _SplashScreenState extends State<SplashScreen>
    with TickerProviderStateMixin {
  late final AnimationController _intro;
  late final AnimationController _pulse;
  late final Animation<double> _textFade;
  Future<bool>? _restoreFuture;
  Timer? _navTimer;

  @override
  void initState() {
    super.initState();
    _restoreFuture = widget.api.restoreSession();
    _intro = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 1400),
    );
    _pulse = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 900),
    );
    _textFade = CurvedAnimation(
      parent: _intro,
      curve: const Interval(0.6, 1.0, curve: Curves.easeOut),
    );

    _intro.forward().whenComplete(() {
      if (mounted) _pulse.repeat(reverse: true);
    });
    _navTimer = Timer(const Duration(milliseconds: 2600), _goToWelcome);
  }

  Future<void> _goToWelcome() async {
    final restored = await (_restoreFuture ?? Future.value(false));
    if (!mounted) return;
    _pulse.stop();
    if (restored || widget.api.isAuthenticated) {
      widget.onAuthenticated();
      return;
    }
    Navigator.of(context).pushReplacement(
      PageRouteBuilder<void>(
        transitionDuration: const Duration(milliseconds: 450),
        pageBuilder: (_, _, _) => WelcomeScreen(
          api: widget.api,
          onAuthenticated: widget.onAuthenticated,
        ),
        transitionsBuilder: (_, animation, _, child) =>
            FadeTransition(opacity: animation, child: child),
      ),
    );
  }

  @override
  void dispose() {
    _navTimer?.cancel();
    _intro.dispose();
    _pulse.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    const orange = Color(0xFFE95420);

    return Scaffold(
      backgroundColor: Colors.white,
      body: Stack(
        children: [
          Positioned(
            top: -56,
            right: -56,
            child: Container(
              width: 170,
              height: 170,
              decoration: const BoxDecoration(
                color: orange,
                shape: BoxShape.circle,
              ),
            ),
          ),
          Positioned(
            bottom: -110,
            left: -90,
            child: Container(
              width: 280,
              height: 280,
              decoration: const BoxDecoration(
                color: orange,
                shape: BoxShape.circle,
              ),
            ),
          ),
          Center(
            child: AnimatedBuilder(
              animation: Listenable.merge([_intro, _pulse]),
              builder: (context, _) => Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  AnimatedRoamnetLogo(
                    height: 150,
                    progress: _intro.value,
                    pulse: _pulse.value,
                  ),
                  const SizedBox(height: 22),
                  Opacity(
                    opacity: _textFade.value,
                    child: Transform.translate(
                      offset: Offset(0, (1 - _textFade.value) * 12),
                      child: Column(
                        children: [
                          RichText(
                            text: TextSpan(
                              style: theme.textTheme.headlineMedium?.copyWith(
                                fontWeight: FontWeight.w800,
                                letterSpacing: -0.6,
                                color: const Color(0xFF1A1A1A),
                              ),
                              children: const [
                                TextSpan(
                                  text: 'roam',
                                  style: TextStyle(color: orange),
                                ),
                                TextSpan(text: 'net'),
                              ],
                            ),
                          ),
                          const SizedBox(height: 4),
                          Text(
                            'UNLIMITED WI-FI',
                            style: theme.textTheme.labelSmall?.copyWith(
                              letterSpacing: 3.2,
                              fontWeight: FontWeight.w600,
                              color: const Color(0xFF6B6B6B),
                            ),
                          ),
                        ],
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }
}
