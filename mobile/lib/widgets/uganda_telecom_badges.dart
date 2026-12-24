import 'package:flutter/material.dart';

enum UgandaCarrier { mtn, airtel, other, none }

UgandaCarrier detectUgandaCarrier(String rawDigits) {
  var digits = rawDigits.replaceAll(RegExp(r'\D'), '');
  if (digits.startsWith('256')) {
    digits = digits.substring(3);
  } else if (digits.startsWith('0')) {
    digits = digits.substring(1);
  }
  if (digits.length < 2) return UgandaCarrier.none;
  final prefix = digits.substring(0, 2);
  if (const {'77', '78', '76', '39', '31'}.contains(prefix)) {
    return UgandaCarrier.mtn;
  }
  if (const {'70', '75', '74', '20'}.contains(prefix)) {
    return UgandaCarrier.airtel;
  }
  return UgandaCarrier.other;
}

String carrierLabel(UgandaCarrier carrier) {
  switch (carrier) {
    case UgandaCarrier.mtn:
      return 'MTN MoMo';
    case UgandaCarrier.airtel:
      return 'Airtel Money';
    case UgandaCarrier.other:
      return 'Mobile Money';
    case UgandaCarrier.none:
      return 'Mobile Money';
  }
}

/// Crisp vector-rendered Uganda flag badge (6 horizontal stripes + center disc).
class UgandaFlagBadge extends StatelessWidget {
  const UgandaFlagBadge({super.key, this.width = 24, this.height = 17});

  final double width;
  final double height;

  @override
  Widget build(BuildContext context) {
    return ClipRRect(
      borderRadius: BorderRadius.circular(3.5),
      child: SizedBox(
        width: width,
        height: height,
        child: CustomPaint(painter: _UgandaFlagPainter()),
      ),
    );
  }
}

class _UgandaFlagPainter extends CustomPainter {
  @override
  void paint(Canvas canvas, Size size) {
    const colors = [
      Color(0xFF111111),
      Color(0xFFFCDC04),
      Color(0xFFD90000),
      Color(0xFF111111),
      Color(0xFFFCDC04),
      Color(0xFFD90000),
    ];
    final stripeH = size.height / 6;
    final paint = Paint();
    for (var i = 0; i < 6; i++) {
      paint.color = colors[i];
      canvas.drawRect(
        Rect.fromLTWH(0, i * stripeH, size.width, stripeH + 0.3),
        paint,
      );
    }
    final center = Offset(size.width / 2, size.height / 2);
    canvas.drawCircle(
      center,
      size.height * 0.22,
      Paint()..color = Colors.white,
    );
    canvas.drawCircle(
      center,
      size.height * 0.10,
      Paint()..color = const Color(0xFFD90000),
    );
  }

  @override
  bool shouldRepaint(covariant CustomPainter oldDelegate) => false;
}

/// Auto-detected MTN or Airtel carrier emblem pill shown inside phone inputs.
class CarrierBadge extends StatelessWidget {
  const CarrierBadge({super.key, required this.carrier});

  final UgandaCarrier carrier;

  @override
  Widget build(BuildContext context) {
    switch (carrier) {
      case UgandaCarrier.mtn:
        return Container(
          key: const ValueKey('carrier_mtn'),
          padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 4),
          decoration: BoxDecoration(
            color: const Color(0xFFFFCC00),
            borderRadius: BorderRadius.circular(99),
            border: Border.all(color: const Color(0xFF111111), width: 1.1),
          ),
          child: const Text(
            'MTN',
            style: TextStyle(
              fontSize: 10,
              fontWeight: FontWeight.w900,
              letterSpacing: 0.5,
              color: Color(0xFF111111),
            ),
          ),
        );
      case UgandaCarrier.airtel:
        return Container(
          key: const ValueKey('carrier_airtel'),
          padding: const EdgeInsets.symmetric(horizontal: 9, vertical: 4),
          decoration: BoxDecoration(
            color: const Color(0xFFE40000),
            borderRadius: BorderRadius.circular(99),
          ),
          child: const Text(
            'airtel',
            style: TextStyle(
              fontSize: 10.5,
              fontWeight: FontWeight.w800,
              letterSpacing: 0.2,
              color: Colors.white,
            ),
          ),
        );
      case UgandaCarrier.other:
      case UgandaCarrier.none:
        return const SizedBox.shrink();
    }
  }
}
