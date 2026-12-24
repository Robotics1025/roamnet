import 'package:flutter/material.dart';
import 'package:flutter_svg/flutter_svg.dart';

/// Aspect ratio of the Roamnet logo SVG viewBox (1216 x 1294).
const double _logoAspect = 1216 / 1294;

/// Static Roamnet cloud-globe logo rendered from the vector asset.
class RoamnetLogo extends StatelessWidget {
  const RoamnetLogo({super.key, this.height = 96});

  final double height;

  @override
  Widget build(BuildContext context) {
    return SvgPicture.asset(
      'assets/logo/roamnet_logo.svg',
      height: height,
      width: height * _logoAspect,
    );
  }
}

/// Animated Roamnet logo built from two vector layers:
/// the orange cloud/globe grid and the charcoal cloud/network nodes.
///
/// [progress] runs 0 -> 1 for the entrance; [pulse] runs 0 -> 1 repeatedly
/// for a subtle breathing effect once the logo has landed.
class AnimatedRoamnetLogo extends StatelessWidget {
  const AnimatedRoamnetLogo({
    super.key,
    required this.progress,
    this.pulse = 0,
    this.height = 140,
  });

  final double progress;
  final double pulse;
  final double height;

  double _interval(double begin, double end, Curve curve) {
    final t = ((progress - begin) / (end - begin)).clamp(0.0, 1.0);
    return curve.transform(t);
  }

  @override
  Widget build(BuildContext context) {
    final width = height * _logoAspect;

    // Orange layer: cloud + globe grid pops in first.
    final orangeT = _interval(0.0, 0.55, Curves.easeOutBack);
    final orangeFade = _interval(0.0, 0.35, Curves.easeOut);

    // Charcoal layer: second cloud + network links slide up after.
    final darkT = _interval(0.3, 0.85, Curves.easeOutCubic);

    // Gentle breathing once landed.
    final breathe = 1.0 + 0.025 * Curves.easeInOut.transform(pulse);

    return SizedBox(
      width: width,
      height: height,
      child: Transform.scale(
        scale: breathe,
        child: Stack(
          children: [
            Opacity(
              opacity: orangeFade,
              child: Transform.scale(
                scale: 0.6 + 0.4 * orangeT,
                child: SvgPicture.asset(
                  'assets/logo/roamnet_logo_orange.svg',
                  width: width,
                  height: height,
                ),
              ),
            ),
            Opacity(
              opacity: darkT,
              child: Transform.translate(
                offset: Offset(0, (1 - darkT) * height * 0.12),
                child: SvgPicture.asset(
                  'assets/logo/roamnet_logo_dark.svg',
                  width: width,
                  height: height,
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
