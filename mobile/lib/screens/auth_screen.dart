import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:iconsax_plus/iconsax_plus.dart';
import '../services/api_client.dart';
import '../widgets/roamnet_logo.dart';
import '../widgets/uganda_telecom_badges.dart';

enum _AuthStep { phone, otp, name }

class AuthScreen extends StatefulWidget {
  const AuthScreen({
    super.key,
    required this.api,
    required this.onAuthenticated,
    this.initialRegister = false,
  });

  final RoamnetApi api;
  final VoidCallback onAuthenticated;
  final bool initialRegister;

  @override
  State<AuthScreen> createState() => _AuthScreenState();
}

class _AuthScreenState extends State<AuthScreen>
    with SingleTickerProviderStateMixin {
  final _phoneController = TextEditingController();
  final _inviteController = TextEditingController();
  final _otpController = TextEditingController();
  final _otpFocusNode = FocusNode();
  final _nameController = TextEditingController();
  final _nameFocusNode = FocusNode();

  late final AnimationController _pulseController;
  _AuthStep _step = _AuthStep.phone;
  bool _submitting = false;
  String? _error;

  static const _orange = Color(0xFFE95420);
  static const _dark = Color(0xFF1A1A1A);
  static const _mutedBtn = Color(0xFFECE8E5);
  static const _mutedBtnText = Color(0xFF6B6560);
  static const _softBg = Color(0xFFF9F3F0);

  @override
  void initState() {
    super.initState();
    _pulseController = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 1400),
    )..repeat(reverse: true);
    _phoneController.addListener(_onInputChanged);
    _otpController.addListener(_onInputChanged);
    _nameController.addListener(_onInputChanged);
  }

  void _onInputChanged() {
    if (mounted) setState(() {});
  }

  @override
  void dispose() {
    _phoneController.removeListener(_onInputChanged);
    _otpController.removeListener(_onInputChanged);
    _nameController.removeListener(_onInputChanged);
    _pulseController.dispose();
    _phoneController.dispose();
    _inviteController.dispose();
    _otpController.dispose();
    _otpFocusNode.dispose();
    _nameController.dispose();
    _nameFocusNode.dispose();
    super.dispose();
  }

  String get _phoneDigits =>
      _phoneController.text.replaceAll(RegExp(r'\D'), '');

  String get _otpDigits => _otpController.text.replaceAll(RegExp(r'\D'), '');

  String get _fullPhone => '+256$_phoneDigits';

  bool get _canContinue {
    if (_submitting) return false;
    switch (_step) {
      case _AuthStep.phone:
        return _phoneDigits.length == 9;
      case _AuthStep.otp:
        return _otpDigits.length == 4;
      case _AuthStep.name:
        return _nameController.text.trim().isNotEmpty;
    }
  }

  String _derivedPassword(String phone) {
    final digits = phone.replaceAll(RegExp(r'\D'), '');
    return 'roamnet-otp-$digits';
  }

  void _handlePhoneContinue() {
    if (_phoneDigits.length != 9) {
      setState(() => _error = 'Enter the 9 digits after +256.');
      return;
    }
    FocusScope.of(context).unfocus();
    setState(() {
      _error = null;
      _otpController.clear();
      _step = _AuthStep.otp;
    });
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) _otpFocusNode.requestFocus();
    });
  }

  Future<void> _handleOtpContinue() async {
    if (_otpDigits.length != 4) {
      setState(() => _error = 'Enter the 4-digit verification code.');
      return;
    }

    setState(() {
      _submitting = true;
      _error = null;
    });

    final phone = _fullPhone;
    final secret = _derivedPassword(phone);

    try {
      await widget.api.login(phone: phone, password: secret);
      if (!mounted) return;
      widget.onAuthenticated();
    } catch (_) {
      if (!mounted) return;
      _otpFocusNode.unfocus();
      setState(() {
        _submitting = false;
        _step = _AuthStep.name;
      });
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) _nameFocusNode.requestFocus();
      });
    }
  }

  Future<void> _handleNameComplete() async {
    final name = _nameController.text.trim();
    if (name.isEmpty) {
      setState(() => _error = 'Enter your name.');
      return;
    }
    setState(() {
      _submitting = true;
      _error = null;
    });

    final phone = _fullPhone;
    final secret = _derivedPassword(phone);

    try {
      await widget.api.register(name: name, phone: phone, password: secret);
      if (!mounted) return;
      FocusScope.of(context).unfocus();
      widget.onAuthenticated();
    } catch (e) {
      final message = e.toString().replaceFirst('Exception: ', '');
      if (message.toLowerCase().contains('already exists')) {
        try {
          await widget.api.login(phone: phone, password: secret);
          if (!mounted) return;
          FocusScope.of(context).unfocus();
          widget.onAuthenticated();
          return;
        } catch (_) {}
      }
      if (!mounted) return;
      setState(
        () => _error =
            message.isEmpty ? 'Could not complete setup.' : message,
      );
    } finally {
      if (mounted) {
        setState(() => _submitting = false);
      }
    }
  }

  void _handleContinue() {
    switch (_step) {
      case _AuthStep.phone:
        _handlePhoneContinue();
      case _AuthStep.otp:
        _handleOtpContinue();
      case _AuthStep.name:
        _handleNameComplete();
    }
  }

  void _handleBack() {
    FocusScope.of(context).unfocus();
    if (_step == _AuthStep.otp) {
      setState(() {
        _step = _AuthStep.phone;
        _error = null;
      });
    } else if (_step == _AuthStep.name) {
      setState(() {
        _step = _AuthStep.otp;
        _error = null;
      });
    } else {
      Navigator.of(context).maybePop();
    }
  }

  Widget _buildOtpBoxes() {
    final code = _otpDigits;
    return GestureDetector(
      onTap: () => _otpFocusNode.requestFocus(),
      child: Stack(
        alignment: Alignment.center,
        children: [
          Row(
            mainAxisAlignment: MainAxisAlignment.center,
            children: List.generate(4, (index) {
              final hasDigit = index < code.length;
              final isActive = index == code.length ||
                  (code.length == 4 && index == 3);
              return Container(
                width: 60,
                height: 64,
                margin: const EdgeInsets.symmetric(horizontal: 7),
                alignment: Alignment.center,
                decoration: BoxDecoration(
                  color: hasDigit ? _softBg : Colors.white,
                  borderRadius: BorderRadius.circular(18),
                  border: Border.all(
                    color: isActive
                        ? _orange
                        : hasDigit
                            ? _orange.withValues(alpha: 0.65)
                            : _dark.withValues(alpha: 0.35),
                    width: isActive ? 1.8 : 1.2,
                  ),
                ),
                child: Text(
                  hasDigit ? code[index] : '',
                  style: const TextStyle(
                    fontSize: 24,
                    fontWeight: FontWeight.w700,
                    color: _dark,
                  ),
                ),
              );
            }),
          ),
          Opacity(
            opacity: 0,
            child: SizedBox(
              width: 280,
              height: 64,
              child: TextField(
                key: const ValueKey('otp_field'),
                controller: _otpController,
                focusNode: _otpFocusNode,
                keyboardType: TextInputType.number,
                textInputAction: TextInputAction.done,
                enableInteractiveSelection: false,
                inputFormatters: [
                  FilteringTextInputFormatter.digitsOnly,
                  LengthLimitingTextInputFormatter(4),
                ],
                onSubmitted: (_) {
                  if (_canContinue) _handleContinue();
                },
              ),
            ),
          ),
        ],
      ),
    );
  }

  Future<void> _openInviteBottomSheet() async {
    final tempController = TextEditingController(text: _inviteController.text);
    final applied = await showModalBottomSheet<String>(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      builder: (sheetCtx) {
        final bottomInset = MediaQuery.viewInsetsOf(sheetCtx).bottom;
        return Padding(
          padding: EdgeInsets.only(bottom: bottomInset),
          child: Container(
            padding: const EdgeInsets.fromLTRB(24, 16, 24, 26),
            decoration: const BoxDecoration(
              color: Colors.white,
              borderRadius: BorderRadius.vertical(top: Radius.circular(32)),
            ),
            child: SafeArea(
              top: false,
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Center(
                    child: Container(
                      width: 42,
                      height: 4,
                      decoration: BoxDecoration(
                        color: Colors.black12,
                        borderRadius: BorderRadius.circular(99),
                      ),
                    ),
                  ),
                  const SizedBox(height: 18),
                  const Text(
                    'Enter Invite Code',
                    style: TextStyle(
                      fontSize: 18,
                      fontWeight: FontWeight.w800,
                      color: _dark,
                    ),
                  ),
                  const SizedBox(height: 6),
                  Text(
                    'Have a referral code from a friend? Add it below.',
                    style: TextStyle(
                      fontSize: 13,
                      color: _dark.withValues(alpha: 0.6),
                    ),
                  ),
                  const SizedBox(height: 16),
                  TextField(
                    controller: tempController,
                    autofocus: true,
                    textCapitalization: TextCapitalization.characters,
                    textInputAction: TextInputAction.done,
                    onSubmitted: (v) =>
                        Navigator.of(sheetCtx).pop(v.trim()),
                    decoration: InputDecoration(
                      hintText: 'ROAM-XXXX',
                      filled: true,
                      fillColor: _softBg,
                      contentPadding: const EdgeInsets.symmetric(
                        horizontal: 18,
                        vertical: 15,
                      ),
                      border: OutlineInputBorder(
                        borderRadius: BorderRadius.circular(16),
                        borderSide: BorderSide.none,
                      ),
                      focusedBorder: OutlineInputBorder(
                        borderRadius: BorderRadius.circular(16),
                        borderSide: const BorderSide(
                          color: _orange,
                          width: 1.5,
                        ),
                      ),
                    ),
                  ),
                  const SizedBox(height: 18),
                  SizedBox(
                    height: 52,
                    child: FilledButton(
                      onPressed: () => Navigator.of(sheetCtx)
                          .pop(tempController.text.trim()),
                      style: FilledButton.styleFrom(
                        backgroundColor: _orange,
                        shape: RoundedRectangleBorder(
                          borderRadius: BorderRadius.circular(14),
                        ),
                      ),
                      child: const Text(
                        'Apply Code',
                        style: TextStyle(
                          fontSize: 15,
                          fontWeight: FontWeight.w700,
                        ),
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
        );
      },
    );
    if (applied != null && mounted) {
      setState(() => _inviteController.text = applied);
    }
  }

  Widget _buildInviteCard(ThemeData theme) {
    final hasCode = _inviteController.text.trim().isNotEmpty;
    return InkWell(
      borderRadius: BorderRadius.circular(18),
      onTap: _openInviteBottomSheet,
      child: CustomPaint(
        painter: _DashedBorderPainter(
          color: _orange.withValues(alpha: 0.38),
          radius: 18,
        ),
        child: Container(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 14),
          decoration: BoxDecoration(
            color: _softBg,
            borderRadius: BorderRadius.circular(18),
          ),
          child: Row(
            children: [
              Container(
                width: 40,
                height: 40,
                decoration: const BoxDecoration(
                  color: Colors.white,
                  shape: BoxShape.circle,
                ),
                child: const Icon(
                  IconsaxPlusLinear.gift,
                  size: 20,
                  color: _dark,
                ),
              ),
              const SizedBox(width: 14),
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      hasCode
                          ? 'Invite code: ${_inviteController.text.trim()}'
                          : 'Have an invite code?',
                      style: theme.textTheme.bodyMedium?.copyWith(
                        fontWeight: FontWeight.w700,
                        color: _dark,
                      ),
                    ),
                    const SizedBox(height: 2),
                    Text(
                      hasCode ? 'Tap to edit' : 'Add it (optional)',
                      style: theme.textTheme.bodySmall?.copyWith(
                        color: _orange,
                        fontWeight: FontWeight.w500,
                      ),
                    ),
                  ],
                ),
              ),
              const Icon(
                IconsaxPlusLinear.arrow_right_3,
                size: 18,
                color: _dark,
              ),
            ],
          ),
        ),
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final enabled = _canContinue;
    final keyboardOpen = MediaQuery.viewInsetsOf(context).bottom > 0;

    return Scaffold(
      backgroundColor: _orange,
      body: Column(
        children: [
          SafeArea(
            bottom: false,
            child: AnimatedPadding(
              duration: const Duration(milliseconds: 180),
              padding: EdgeInsets.fromLTRB(
                8,
                4,
                16,
                keyboardOpen ? 10 : 22,
              ),
              child: Column(
                children: [
                  Align(
                    alignment: Alignment.centerLeft,
                    child: IconButton(
                      onPressed: _submitting ? null : _handleBack,
                      icon: const Icon(
                        IconsaxPlusLinear.arrow_left,
                        color: Colors.white,
                      ),
                    ),
                  ),
                  AnimatedBuilder(
                    animation: _pulseController,
                    builder: (context, _) => Container(
                      padding: EdgeInsets.all(keyboardOpen ? 10 : 16),
                      decoration: BoxDecoration(
                        color: Colors.white,
                        shape: BoxShape.circle,
                        boxShadow: [
                          BoxShadow(
                            color: Colors.black.withValues(alpha: 0.14),
                            blurRadius: 22,
                            offset: const Offset(0, 8),
                          ),
                        ],
                      ),
                      child: AnimatedRoamnetLogo(
                        height: keyboardOpen ? 48 : 82,
                        progress: 1.0,
                        pulse: _pulseController.value,
                      ),
                    ),
                  ),
                ],
              ),
            ),
          ),
          Expanded(
            child: Container(
              width: double.infinity,
              decoration: const BoxDecoration(
                color: Colors.white,
                borderRadius: BorderRadius.vertical(top: Radius.circular(32)),
              ),
              child: SafeArea(
                top: false,
                child: LayoutBuilder(
                  builder: (context, constraints) => SingleChildScrollView(
                    keyboardDismissBehavior:
                        ScrollViewKeyboardDismissBehavior.onDrag,
                    padding: const EdgeInsets.fromLTRB(22, 28, 22, 22),
                    child: ConstrainedBox(
                      constraints: BoxConstraints(
                        minHeight: (constraints.maxHeight - 50)
                            .clamp(0.0, double.infinity),
                      ),
                      child: IntrinsicHeight(
                        child: Column(
                          crossAxisAlignment: CrossAxisAlignment.stretch,
                          children: [
                            if (_step == _AuthStep.phone) ...[
                              Row(
                                children: [
                                  Container(
                                    height: 58,
                                    padding: const EdgeInsets.symmetric(
                                      horizontal: 16,
                                    ),
                                    decoration: BoxDecoration(
                                      color: Colors.white,
                                      borderRadius: BorderRadius.circular(29),
                                      border: Border.all(
                                        color: _dark.withValues(alpha: 0.7),
                                        width: 1.1,
                                      ),
                                    ),
                                    child: const Row(
                                      mainAxisSize: MainAxisSize.min,
                                      children: [
                                        UgandaFlagBadge(),
                                        SizedBox(width: 8),
                                        Text(
                                          '+256',
                                          style: TextStyle(
                                            fontSize: 16,
                                            fontWeight: FontWeight.w500,
                                            color: _dark,
                                          ),
                                        ),
                                      ],
                                    ),
                                  ),
                                  const SizedBox(width: 12),
                                  Expanded(
                                    child: TextField(
                                      key: const ValueKey('phone_field'),
                                      controller: _phoneController,
                                      keyboardType: TextInputType.phone,
                                      textInputAction: TextInputAction.done,
                                      inputFormatters: [
                                        FilteringTextInputFormatter.digitsOnly,
                                        LengthLimitingTextInputFormatter(9),
                                      ],
                                      onSubmitted: (_) {
                                        if (_canContinue) _handleContinue();
                                      },
                                      style: const TextStyle(
                                        fontSize: 16,
                                        letterSpacing: 1.1,
                                        color: _dark,
                                      ),
                                      decoration: InputDecoration(
                                        hintText: '7XX XXX XXX',
                                        hintStyle: TextStyle(
                                          color: _dark.withValues(alpha: 0.42),
                                          letterSpacing: 1.1,
                                        ),
                                        suffixIcon: Padding(
                                          padding: const EdgeInsets.only(
                                            right: 12,
                                          ),
                                          child: CarrierBadge(
                                            carrier: detectUgandaCarrier(
                                              _phoneDigits,
                                            ),
                                          ),
                                        ),
                                        suffixIconConstraints:
                                            const BoxConstraints(
                                          minWidth: 0,
                                          minHeight: 0,
                                        ),
                                        filled: true,
                                        fillColor: Colors.white,
                                        contentPadding:
                                            const EdgeInsets.symmetric(
                                          horizontal: 20,
                                          vertical: 17,
                                        ),
                                        border: OutlineInputBorder(
                                          borderRadius:
                                              BorderRadius.circular(29),
                                          borderSide: BorderSide(
                                            color: _dark.withValues(alpha: 0.7),
                                            width: 1.1,
                                          ),
                                        ),
                                        enabledBorder: OutlineInputBorder(
                                          borderRadius:
                                              BorderRadius.circular(29),
                                          borderSide: BorderSide(
                                            color: _dark.withValues(alpha: 0.7),
                                            width: 1.1,
                                          ),
                                        ),
                                        focusedBorder: OutlineInputBorder(
                                          borderRadius:
                                              BorderRadius.circular(29),
                                          borderSide: const BorderSide(
                                            color: _orange,
                                            width: 1.6,
                                          ),
                                        ),
                                      ),
                                    ),
                                  ),
                                ],
                              ),
                              const SizedBox(height: 14),
                              Text(
                                'Enter the 9 digits after +256.',
                                textAlign: TextAlign.center,
                                style: theme.textTheme.bodyMedium?.copyWith(
                                  color: _dark.withValues(alpha: 0.6),
                                ),
                              ),
                              const SizedBox(height: 22),
                              _buildInviteCard(theme),
                            ] else if (_step == _AuthStep.otp) ...[
                              Text(
                                'Enter verification code',
                                textAlign: TextAlign.center,
                                style: theme.textTheme.titleMedium?.copyWith(
                                  fontWeight: FontWeight.w700,
                                  color: _dark,
                                ),
                              ),
                              const SizedBox(height: 6),
                              Text(
                                'Code sent to $_fullPhone (demo OTP: 1234)',
                                textAlign: TextAlign.center,
                                style: theme.textTheme.bodySmall?.copyWith(
                                  color: _dark.withValues(alpha: 0.6),
                                ),
                              ),
                              const SizedBox(height: 24),
                              _buildOtpBoxes(),
                            ] else ...[
                              Text(
                                "What's your name?",
                                textAlign: TextAlign.center,
                                style: theme.textTheme.titleMedium?.copyWith(
                                  fontWeight: FontWeight.w700,
                                  color: _dark,
                                ),
                              ),
                              const SizedBox(height: 6),
                              Text(
                                'Complete your Roamnet profile to get online.',
                                textAlign: TextAlign.center,
                                style: theme.textTheme.bodySmall?.copyWith(
                                  color: _dark.withValues(alpha: 0.6),
                                ),
                              ),
                              const SizedBox(height: 20),
                              TextField(
                                key: const ValueKey('name_field'),
                                controller: _nameController,
                                focusNode: _nameFocusNode,
                                keyboardType: TextInputType.name,
                                textCapitalization: TextCapitalization.words,
                                textInputAction: TextInputAction.done,
                                onSubmitted: (_) {
                                  if (_canContinue) _handleContinue();
                                },
                                style: const TextStyle(
                                  fontSize: 16,
                                  color: _dark,
                                ),
                                decoration: InputDecoration(
                                  hintText: 'Your name',
                                  prefixIcon: const Icon(
                                    IconsaxPlusLinear.user,
                                    size: 20,
                                  ),
                                  filled: true,
                                  fillColor: Colors.white,
                                  contentPadding: const EdgeInsets.symmetric(
                                    horizontal: 20,
                                    vertical: 17,
                                  ),
                                  border: OutlineInputBorder(
                                    borderRadius: BorderRadius.circular(29),
                                    borderSide: BorderSide(
                                      color: _dark.withValues(alpha: 0.7),
                                      width: 1.1,
                                    ),
                                  ),
                                  enabledBorder: OutlineInputBorder(
                                    borderRadius: BorderRadius.circular(29),
                                    borderSide: BorderSide(
                                      color: _dark.withValues(alpha: 0.7),
                                      width: 1.1,
                                    ),
                                  ),
                                  focusedBorder: OutlineInputBorder(
                                    borderRadius: BorderRadius.circular(29),
                                    borderSide: const BorderSide(
                                      color: _orange,
                                      width: 1.6,
                                    ),
                                  ),
                                ),
                              ),
                            ],
                            if (_error != null) ...[
                              const SizedBox(height: 12),
                              Text(
                                _error!,
                                textAlign: TextAlign.center,
                                style: TextStyle(color: theme.colorScheme.error),
                              ),
                            ],
                            const Spacer(),
                            const SizedBox(height: 20),
                            SizedBox(
                              height: 54,
                              child: FilledButton(
                                onPressed: enabled ? _handleContinue : null,
                                style: FilledButton.styleFrom(
                                  backgroundColor: _orange,
                                  disabledBackgroundColor: _mutedBtn,
                                  foregroundColor: Colors.white,
                                  disabledForegroundColor: _mutedBtnText,
                                  shape: RoundedRectangleBorder(
                                    borderRadius: BorderRadius.circular(14),
                                  ),
                                ),
                                child: _submitting
                                    ? const SizedBox(
                                        width: 20,
                                        height: 20,
                                        child: CircularProgressIndicator(
                                          strokeWidth: 2,
                                          color: Colors.white,
                                        ),
                                      )
                                    : const Text(
                                        'Continue',
                                        style: TextStyle(
                                          fontSize: 16,
                                          fontWeight: FontWeight.w600,
                                        ),
                                      ),
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                  ),
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _DashedBorderPainter extends CustomPainter {
  _DashedBorderPainter({required this.color, required this.radius});

  final Color color;
  final double radius;

  @override
  void paint(Canvas canvas, Size size) {
    final paint = Paint()
      ..color = color
      ..strokeWidth = 1.2
      ..style = PaintingStyle.stroke;

    final rrect = RRect.fromRectAndRadius(
      Offset.zero & size,
      Radius.circular(radius),
    );
    final path = Path()..addRRect(rrect);

    const dashWidth = 6.0;
    const dashSpace = 4.0;
    for (final metric in path.computeMetrics()) {
      var distance = 0.0;
      while (distance < metric.length) {
        canvas.drawPath(
          metric.extractPath(distance, distance + dashWidth),
          paint,
        );
        distance += dashWidth + dashSpace;
      }
    }
  }

  @override
  bool shouldRepaint(covariant _DashedBorderPainter oldDelegate) =>
      oldDelegate.color != color || oldDelegate.radius != radius;
}
