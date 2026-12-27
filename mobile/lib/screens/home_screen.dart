import 'dart:async';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:iconsax_plus/iconsax_plus.dart';
import 'package:loading_animation_widget/loading_animation_widget.dart';
import 'package:shared_preferences/shared_preferences.dart';
import '../services/api_client.dart';
import '../services/vpn_tunnel_service.dart';
import '../widgets/uganda_telecom_badges.dart';

enum _PaymentDialogStage { awaitingPin, processing, confirmed, failed }

class HomeScreen extends StatefulWidget {
  const HomeScreen({
    super.key,
    required this.api,
    required this.onSignedOut,
  });

  final RoamnetApi api;
  final VoidCallback onSignedOut;

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  static const _darkBg = Color(0xFF221D26);
  static const _darkCard = Color(0xFF2E2834);
  static const _orange = Color(0xFFE95420);
  static const _amber = Color(0xFFF59E0B);
  static const _coral = Color(0xFFFB7185);
  static const _settingsSurface = Color(0xFFF6F6F9);

  int _tab = 0;
  List<PlanItem> _plans = [];
  List<NodeItem> _nodes = [];
  bool _loadingPlans = true;
  bool _loadingNodes = true;
  int _selectedPlanIndex = 0;
  SubscriptionInfo? _subscription;
  VpnConnectionInfo? _vpn;
  bool _connecting = false;
  bool _autoConnectPref = true;
  bool _expiryAlertsPref = true;
  final List<String> _receipts = [];
  Timer? _ticker;
  StreamSubscription<VpnStage>? _vpnStageSub;

  @override
  void initState() {
    super.initState();
    _loadPreferences();
    _loadPlans();
    _loadNodes();
    _vpnStageSub = VpnTunnelService.instance.stageStream.listen((stage) {
      if (!mounted) return;
      if (stage == VpnStage.disconnected ||
          stage == VpnStage.denied ||
          stage == VpnStage.noConnection) {
        if (_vpn != null) {
          setState(() => _vpn = null);
        }
      }
    });
    _ticker = Timer.periodic(const Duration(seconds: 1), (_) {
      if (mounted && (_vpn != null || _subscription != null)) {
        setState(() {});
      }
    });
  }

  @override
  void dispose() {
    _vpnStageSub?.cancel();
    _ticker?.cancel();
    super.dispose();
  }

  Future<void> _loadPreferences() async {
    try {
      final prefs = await SharedPreferences.getInstance();
      final autoConn = prefs.getBool('roamnet_pref_autoconnect') ?? true;
      final alerts = prefs.getBool('roamnet_pref_expiry_alerts') ?? true;
      final savedReceipts = prefs.getStringList('roamnet_receipts') ?? [];
      if (!mounted) return;
      setState(() {
        _autoConnectPref = autoConn;
        _expiryAlertsPref = alerts;
        if (savedReceipts.isNotEmpty && _receipts.isEmpty) {
          _receipts.addAll(savedReceipts);
        }
      });
    } catch (_) {}
  }

  Future<void> _saveBoolPref(String key, bool value) async {
    try {
      final prefs = await SharedPreferences.getInstance();
      await prefs.setBool(key, value);
    } catch (_) {}
  }

  Future<void> _persistReceipts() async {
    try {
      final prefs = await SharedPreferences.getInstance();
      await prefs.setStringList(
        'roamnet_receipts',
        _receipts.take(15).toList(),
      );
    } catch (_) {}
  }

  bool get _hasActiveSubscription {
    final exp = _vpn?.expiresAt ?? _subscription?.expiresAt;
    if (exp == null) return false;
    final now = DateTime.now().millisecondsSinceEpoch ~/ 1000;
    return exp > now;
  }

  Future<void> _loadPlans() async {
    if (mounted) setState(() => _loadingPlans = true);
    try {
      final list = await widget.api.getPlans();
      if (!mounted) return;
      setState(() {
        _plans = list;
        if (_plans.isEmpty) {
          _selectedPlanIndex = 0;
        } else if (_selectedPlanIndex >= _plans.length) {
          _selectedPlanIndex = _plans.length > 1 ? 1 : 0;
        } else if (_selectedPlanIndex == 0 && _plans.length > 1) {
          _selectedPlanIndex = 1;
        }
      });
    } catch (e) {
      _showSnack(e.toString().replaceFirst('Exception: ', ''));
    } finally {
      if (mounted) setState(() => _loadingPlans = false);
    }
  }

  Future<void> _loadNodes() async {
    if (mounted) setState(() => _loadingNodes = true);
    try {
      final list = await widget.api.getNodes();
      if (!mounted) return;
      setState(() => _nodes = list);
    } catch (_) {
      // Non-fatal if nodes endpoint isn't populated yet
    } finally {
      if (mounted) setState(() => _loadingNodes = false);
    }
  }

  void _goToPackages() {
    setState(() => _tab = 2);
    if (_plans.isEmpty && !_loadingPlans) {
      _loadPlans();
    }
  }

  Future<void> _handleConnectTap() async {
    if (_vpn != null) {
      setState(() => _connecting = true);
      try {
        await VpnTunnelService.instance.disconnect();
        if (!mounted) return;
        setState(() => _vpn = null);
        _showSnack('Disconnected from Roamnet');
      } catch (e) {
        _showSnack('Disconnect failed: $e');
      } finally {
        if (mounted) setState(() => _connecting = false);
      }
      return;
    }

    setState(() => _connecting = true);
    try {
      final info = await widget.api.connectVpn();
      try {
        await VpnTunnelService.instance.connect(info.wireguardConfig);
      } catch (tunnelError) {
        if (!mounted) return;
        _showSnack(
          'Tunnel error: ${tunnelError.toString().replaceFirst('Exception: ', '')}',
        );
        return;
      }
      if (!mounted) return;
      setState(() {
        _vpn = info;
        _subscription ??= SubscriptionInfo(
          subscriptionId: info.subscriptionId,
          planId: '',
          planName: 'Active Package',
          expiresAt: info.expiresAt,
          status: 'active',
        );
      });
      _showSnack('Connected via ${info.exitRouterSite}');
    } catch (_) {
      if (!mounted) return;
      _goToPackages();
      if (_plans.isEmpty) {
        await _loadPlans();
      }
    } finally {
      if (mounted) setState(() => _connecting = false);
    }
  }

  String _prefilledMomoDigits() {
    final raw = (widget.api.phoneOrEmail ?? '').replaceAll(RegExp(r'\D'), '');
    if (raw.startsWith('256') && raw.length >= 12) {
      return raw.substring(3, 12);
    }
    if (raw.length == 9) return raw;
    return '';
  }

  Future<void> _openMobileMoneySheet(PlanItem plan) async {
    final controller = TextEditingController(text: _prefilledMomoDigits());
    String? sheetError;

    final chosenDigits = await showModalBottomSheet<String>(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      builder: (sheetCtx) {
        return StatefulBuilder(
          builder: (ctx, setSheetState) {
            final digits = controller.text.replaceAll(RegExp(r'\D'), '');
            final carrier = detectUgandaCarrier(digits);
            final canPay = digits.length == 9;
            final bottomInset = MediaQuery.viewInsetsOf(ctx).bottom;

            void proceedToPin() {
              if (digits.length != 9) {
                setSheetState(
                  () =>
                      sheetError = 'Enter a valid 9-digit Mobile Money number.',
                );
                return;
              }
              Navigator.of(sheetCtx).pop(digits);
            }

            return Padding(
              padding: EdgeInsets.only(bottom: bottomInset),
              child: Container(
                padding: const EdgeInsets.fromLTRB(24, 14, 24, 26),
                decoration: const BoxDecoration(
                  color: Colors.white,
                  borderRadius: BorderRadius.vertical(top: Radius.circular(32)),
                ),
                child: SafeArea(
                  top: false,
                  child: SingleChildScrollView(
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
                        Row(
                          mainAxisAlignment: MainAxisAlignment.spaceBetween,
                          children: [
                            const Text(
                              'Mobile Money Payment',
                              style: TextStyle(
                                fontSize: 18,
                                fontWeight: FontWeight.w800,
                                color: _darkBg,
                              ),
                            ),
                            IconButton(
                              onPressed: () => Navigator.of(sheetCtx).pop(),
                              icon: const Icon(
                                IconsaxPlusLinear.close_circle,
                                size: 22,
                                color: _darkBg,
                              ),
                            ),
                          ],
                        ),
                        Container(
                          padding: const EdgeInsets.all(14),
                          decoration: BoxDecoration(
                            color: const Color(0xFFFFF5F0),
                            borderRadius: BorderRadius.circular(18),
                            border: Border.all(
                              color: _orange.withValues(alpha: 0.25),
                            ),
                          ),
                          child: Row(
                            mainAxisAlignment: MainAxisAlignment.spaceBetween,
                            children: [
                              Column(
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  Text(
                                    plan.name,
                                    style: const TextStyle(
                                      fontWeight: FontWeight.w700,
                                      fontSize: 15,
                                      color: _darkBg,
                                    ),
                                  ),
                                  const SizedBox(height: 2),
                                  Text(
                                    '${plan.formattedDuration} · Unlimited · ${plan.formattedSpeed}',
                                    style: TextStyle(
                                      fontSize: 12,
                                      color: _darkBg.withValues(alpha: 0.65),
                                    ),
                                  ),
                                ],
                              ),
                              Text(
                                plan.formattedPrice,
                                style: const TextStyle(
                                  fontWeight: FontWeight.w800,
                                  fontSize: 16,
                                  color: _orange,
                                ),
                              ),
                            ],
                          ),
                        ),
                        const SizedBox(height: 18),
                        const Text(
                          'Enter Mobile Money number',
                          style: TextStyle(
                            fontSize: 13,
                            fontWeight: FontWeight.w600,
                            color: _darkBg,
                          ),
                        ),
                        const SizedBox(height: 10),
                        Row(
                          children: [
                            Container(
                              height: 54,
                              padding:
                                  const EdgeInsets.symmetric(horizontal: 14),
                              decoration: BoxDecoration(
                                borderRadius: BorderRadius.circular(27),
                                border: Border.all(
                                  color: _darkBg.withValues(alpha: 0.55),
                                ),
                              ),
                              child: const Row(
                                mainAxisSize: MainAxisSize.min,
                                children: [
                                  UgandaFlagBadge(),
                                  SizedBox(width: 7),
                                  Text(
                                    '+256',
                                    style: TextStyle(
                                      fontWeight: FontWeight.w600,
                                      color: _darkBg,
                                    ),
                                  ),
                                ],
                              ),
                            ),
                            const SizedBox(width: 10),
                            Expanded(
                              child: TextField(
                                key: const ValueKey('momo_phone_field'),
                                controller: controller,
                                keyboardType: TextInputType.phone,
                                inputFormatters: [
                                  FilteringTextInputFormatter.digitsOnly,
                                  LengthLimitingTextInputFormatter(9),
                                ],
                                onChanged: (_) => setSheetState(() {}),
                                onSubmitted: (_) {
                                  if (canPay) proceedToPin();
                                },
                                decoration: InputDecoration(
                                  hintText: '7XX XXX XXX',
                                  suffixIcon: Padding(
                                    padding: const EdgeInsets.only(right: 12),
                                    child: CarrierBadge(carrier: carrier),
                                  ),
                                  suffixIconConstraints: const BoxConstraints(
                                    minWidth: 0,
                                    minHeight: 0,
                                  ),
                                  filled: true,
                                  fillColor: Colors.white,
                                  contentPadding: const EdgeInsets.symmetric(
                                    horizontal: 18,
                                    vertical: 15,
                                  ),
                                  border: OutlineInputBorder(
                                    borderRadius: BorderRadius.circular(27),
                                    borderSide: BorderSide(
                                      color: _darkBg.withValues(alpha: 0.55),
                                    ),
                                  ),
                                  enabledBorder: OutlineInputBorder(
                                    borderRadius: BorderRadius.circular(27),
                                    borderSide: BorderSide(
                                      color: _darkBg.withValues(alpha: 0.55),
                                    ),
                                  ),
                                  focusedBorder: OutlineInputBorder(
                                    borderRadius: BorderRadius.circular(27),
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
                        if (sheetError != null) ...[
                          const SizedBox(height: 10),
                          Text(
                            sheetError ?? '',
                            style: const TextStyle(
                              color: Colors.redAccent,
                              fontSize: 13,
                            ),
                          ),
                        ],
                        const SizedBox(height: 20),
                        SizedBox(
                          height: 54,
                          child: DecoratedBox(
                            decoration: BoxDecoration(
                              gradient: canPay
                                  ? const LinearGradient(
                                      colors: [_orange, _amber],
                                    )
                                  : null,
                              color: canPay ? null : const Color(0xFFECE8E5),
                              borderRadius: BorderRadius.circular(27),
                            ),
                            child: ElevatedButton(
                              key: const ValueKey('momo_pay_button'),
                              onPressed: canPay ? proceedToPin : null,
                              style: ElevatedButton.styleFrom(
                                backgroundColor: Colors.transparent,
                                disabledBackgroundColor: Colors.transparent,
                                shadowColor: Colors.transparent,
                                foregroundColor: Colors.white,
                                shape: const StadiumBorder(),
                              ),
                              child: Text(
                                'Pay ${plan.formattedPrice} · ${carrierLabel(carrier)}',
                                style: const TextStyle(
                                  fontSize: 15,
                                  fontWeight: FontWeight.w700,
                                ),
                              ),
                            ),
                          ),
                        ),
                      ],
                    ),
                  ),
                ),
              ),
            );
          },
        );
      },
    );

    if (chosenDigits == null || !mounted) return;
    await _openPinAndConfirmationDialog(plan: plan, digits: chosenDigits);
  }

  Future<void> _openPinAndConfirmationDialog({
    required PlanItem plan,
    required String digits,
  }) async {
    final carrier = detectUgandaCarrier(digits);
    final momoPhone = '+256$digits';
    final pinController = TextEditingController();
    var stage = _PaymentDialogStage.awaitingPin;
    var errorMessage = '';
    String? connectedSite;

    await showDialog<void>(
      context: context,
      barrierDismissible: false,
      builder: (dialogCtx) {
        return StatefulBuilder(
          builder: (ctx, setDialogState) {
            final pinDigits =
                pinController.text.replaceAll(RegExp(r'\D'), '');

            Future<void> confirmPin() async {
              if (pinDigits.length < 4) return;
              setDialogState(() {
                stage = _PaymentDialogStage.processing;
                errorMessage = '';
              });

              final ref =
                  'MOMO-$digits-${DateTime.now().millisecondsSinceEpoch}';
              try {
                final sub = await widget.api.purchasePlan(
                  plan: plan,
                  paymentReference: ref,
                );
                VpnConnectionInfo? vpnInfo;
                try {
                  vpnInfo = await widget.api.connectVpn();
                } catch (_) {}

                if (!mounted) return;
                setState(() {
                  _subscription = sub;
                  if (vpnInfo != null) _vpn = vpnInfo;
                  _receipts.insert(
                    0,
                    '${plan.name} · ${plan.formattedPrice} ($momoPhone)',
                  );
                  _tab = 0;
                });
                _persistReceipts();
                _loadNodes();

                if (!dialogCtx.mounted) return;
                setDialogState(() {
                  connectedSite = vpnInfo?.exitRouterSite;
                  stage = _PaymentDialogStage.confirmed;
                });
              } catch (e) {
                if (!dialogCtx.mounted) return;
                setDialogState(() {
                  errorMessage = e.toString().replaceFirst('Exception: ', '');
                  stage = _PaymentDialogStage.failed;
                });
              }
            }

            return Dialog(
              backgroundColor: Colors.white,
              shape: RoundedRectangleBorder(
                borderRadius: BorderRadius.circular(28),
              ),
              child: Padding(
                padding: const EdgeInsets.fromLTRB(24, 26, 24, 22),
                child: SingleChildScrollView(
                  child: Column(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      if (stage == _PaymentDialogStage.awaitingPin) ...[
                        LoadingAnimationWidget.threeArchedCircle(
                          color: _orange,
                          size: 46,
                        ),
                        const SizedBox(height: 14),
                        CarrierBadge(carrier: carrier),
                        const SizedBox(height: 12),
                        const Text(
                          'Waiting for Mobile Money PIN',
                          textAlign: TextAlign.center,
                          style: TextStyle(
                            fontSize: 17,
                            fontWeight: FontWeight.w800,
                            color: _darkBg,
                          ),
                        ),
                        const SizedBox(height: 8),
                        Text(
                          'A prompt for ${plan.formattedPrice} was sent to $momoPhone.\nEnter your ${carrierLabel(carrier)} PIN to approve.',
                          textAlign: TextAlign.center,
                          style: TextStyle(
                            fontSize: 13,
                            height: 1.4,
                            color: _darkBg.withValues(alpha: 0.65),
                          ),
                        ),
                        const SizedBox(height: 18),
                        TextField(
                          key: const ValueKey('momo_pin_field'),
                          controller: pinController,
                          keyboardType: TextInputType.number,
                          obscureText: true,
                          textAlign: TextAlign.center,
                          inputFormatters: [
                            FilteringTextInputFormatter.digitsOnly,
                            LengthLimitingTextInputFormatter(4),
                          ],
                          onChanged: (_) => setDialogState(() {}),
                          onSubmitted: (_) {
                            if (pinDigits.length == 4) confirmPin();
                          },
                          style: const TextStyle(
                            fontSize: 22,
                            fontWeight: FontWeight.w800,
                            letterSpacing: 10,
                            color: _darkBg,
                          ),
                          decoration: InputDecoration(
                            hintText: '••••',
                            filled: true,
                            fillColor: _settingsSurface,
                            contentPadding: const EdgeInsets.symmetric(
                              horizontal: 16,
                              vertical: 14,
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
                        Row(
                          children: [
                            Expanded(
                              child: OutlinedButton(
                                onPressed: () => Navigator.of(dialogCtx).pop(),
                                style: OutlinedButton.styleFrom(
                                  foregroundColor: _darkBg,
                                  padding:
                                      const EdgeInsets.symmetric(vertical: 13),
                                  shape: const StadiumBorder(),
                                ),
                                child: const Text('Cancel'),
                              ),
                            ),
                            const SizedBox(width: 10),
                            Expanded(
                              child: FilledButton(
                                key: const ValueKey('confirm_momo_pin_button'),
                                onPressed:
                                    pinDigits.length == 4 ? confirmPin : null,
                                style: FilledButton.styleFrom(
                                  backgroundColor: _orange,
                                  padding:
                                      const EdgeInsets.symmetric(vertical: 13),
                                  shape: const StadiumBorder(),
                                ),
                                child: const Text(
                                  'Approve',
                                  style: TextStyle(fontWeight: FontWeight.w700),
                                ),
                              ),
                            ),
                          ],
                        ),
                      ] else if (stage == _PaymentDialogStage.processing) ...[
                        const SizedBox(height: 10),
                        LoadingAnimationWidget.progressiveDots(
                          color: _orange,
                          size: 46,
                        ),
                        const SizedBox(height: 16),
                        const Text(
                          'Confirming transaction...',
                          textAlign: TextAlign.center,
                          style: TextStyle(
                            fontSize: 16,
                            fontWeight: FontWeight.w700,
                            color: _darkBg,
                          ),
                        ),
                        const SizedBox(height: 6),
                        Text(
                          'Activating ${plan.name} and routing you to the nearest router.',
                          textAlign: TextAlign.center,
                          style: TextStyle(
                            fontSize: 13,
                            color: _darkBg.withValues(alpha: 0.65),
                          ),
                        ),
                        const SizedBox(height: 10),
                      ] else if (stage == _PaymentDialogStage.confirmed) ...[
                        Container(
                          width: 66,
                          height: 66,
                          decoration: BoxDecoration(
                            color: const Color(0xFF16A34A).withValues(
                              alpha: 0.14,
                            ),
                            shape: BoxShape.circle,
                          ),
                          child: const Icon(
                            IconsaxPlusBold.tick_circle,
                            color: Color(0xFF16A34A),
                            size: 38,
                          ),
                        ),
                        const SizedBox(height: 14),
                        const Text(
                          'Payment Confirmed!',
                          textAlign: TextAlign.center,
                          style: TextStyle(
                            fontSize: 19,
                            fontWeight: FontWeight.w800,
                            color: _darkBg,
                          ),
                        ),
                        const SizedBox(height: 8),
                        Text(
                          connectedSite != null
                              ? '${plan.name} (${plan.formattedDuration}) is active.\nAuto-connected to $connectedSite.'
                              : '${plan.name} (${plan.formattedDuration}) is now active.',
                          textAlign: TextAlign.center,
                          style: TextStyle(
                            fontSize: 13,
                            height: 1.4,
                            color: _darkBg.withValues(alpha: 0.7),
                          ),
                        ),
                        const SizedBox(height: 20),
                        SizedBox(
                          width: double.infinity,
                          child: FilledButton(
                            key: const ValueKey('payment_done_button'),
                            onPressed: () => Navigator.of(dialogCtx).pop(),
                            style: FilledButton.styleFrom(
                              backgroundColor: const Color(0xFF16A34A),
                              padding: const EdgeInsets.symmetric(vertical: 14),
                              shape: const StadiumBorder(),
                            ),
                            child: const Text(
                              'Done',
                              style: TextStyle(
                                fontSize: 15,
                                fontWeight: FontWeight.w700,
                              ),
                            ),
                          ),
                        ),
                      ] else ...[
                        const Icon(
                          IconsaxPlusBold.close_circle,
                          color: Colors.redAccent,
                          size: 46,
                        ),
                        const SizedBox(height: 12),
                        const Text(
                          'Payment Failed',
                          style: TextStyle(
                            fontSize: 17,
                            fontWeight: FontWeight.w800,
                            color: _darkBg,
                          ),
                        ),
                        const SizedBox(height: 6),
                        Text(
                          errorMessage.isEmpty
                              ? 'Could not complete payment.'
                              : errorMessage,
                          textAlign: TextAlign.center,
                          style: TextStyle(
                            fontSize: 13,
                            color: _darkBg.withValues(alpha: 0.65),
                          ),
                        ),
                        const SizedBox(height: 18),
                        SizedBox(
                          width: double.infinity,
                          child: FilledButton(
                            onPressed: () => Navigator.of(dialogCtx).pop(),
                            style: FilledButton.styleFrom(
                              backgroundColor: _orange,
                              shape: const StadiumBorder(),
                            ),
                            child: const Text('Close'),
                          ),
                        ),
                      ],
                    ],
                  ),
                ),
              ),
            );
          },
        );
      },
    );
  }

  void _showNotificationsSheet() {
    showModalBottomSheet<void>(
      context: context,
      backgroundColor: Colors.white,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(28)),
      ),
      builder: (ctx) => SafeArea(
        child: Padding(
          padding: const EdgeInsets.fromLTRB(24, 20, 24, 24),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              const Text(
                'Activity & Receipts',
                style: TextStyle(
                  fontSize: 18,
                  fontWeight: FontWeight.w800,
                  color: _darkBg,
                ),
              ),
              const SizedBox(height: 12),
              if (_receipts.isEmpty)
                Text(
                  'No recent Mobile Money activations yet.',
                  style: TextStyle(color: _darkBg.withValues(alpha: 0.6)),
                )
              else
                ..._receipts.take(6).map(
                      (r) => ListTile(
                        contentPadding: EdgeInsets.zero,
                        leading: const CircleAvatar(
                          backgroundColor: Color(0xFFFFF5F0),
                          child: Icon(
                            IconsaxPlusBold.flash_1,
                            color: _orange,
                            size: 18,
                          ),
                        ),
                        title: Text(
                          r,
                          style: const TextStyle(
                            fontSize: 14,
                            fontWeight: FontWeight.w600,
                          ),
                        ),
                      ),
                    ),
            ],
          ),
        ),
      ),
    );
  }

  String _referralCode() {
    final digits = (widget.api.phoneOrEmail ?? '').replaceAll(RegExp(r'\D'), '');
    final suffix =
        digits.length >= 4 ? digits.substring(digits.length - 4) : '2026';
    return 'ROAM-$suffix';
  }

  void _openReferralSheet() {
    final code = _referralCode();
    final friendCodeController = TextEditingController();
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      backgroundColor: Colors.transparent,
      builder: (ctx) {
        final bottomInset = MediaQuery.viewInsetsOf(ctx).bottom;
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
              child: SingleChildScrollView(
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
                    Center(
                      child: Container(
                        width: 58,
                        height: 58,
                        decoration: const BoxDecoration(
                          color: Color(0xFFFFF5F0),
                          shape: BoxShape.circle,
                        ),
                        child: const Icon(
                          IconsaxPlusBold.gift,
                          color: _orange,
                          size: 26,
                        ),
                      ),
                    ),
                    const SizedBox(height: 12),
                    const Text(
                      'Referrals & Invite Code',
                      textAlign: TextAlign.center,
                      style: TextStyle(
                        fontSize: 18,
                        fontWeight: FontWeight.w800,
                        color: _darkBg,
                      ),
                    ),
                    const SizedBox(height: 6),
                    Text(
                      'Share your personal code or redeem a friend\'s referral code.',
                      textAlign: TextAlign.center,
                      style: TextStyle(
                        fontSize: 13,
                        color: _darkBg.withValues(alpha: 0.65),
                      ),
                    ),
                    const SizedBox(height: 16),
                    Container(
                      padding: const EdgeInsets.symmetric(
                        horizontal: 18,
                        vertical: 12,
                      ),
                      decoration: BoxDecoration(
                        color: _settingsSurface,
                        borderRadius: BorderRadius.circular(18),
                        border: Border.all(
                          color: _orange.withValues(alpha: 0.3),
                        ),
                      ),
                      child: Row(
                        mainAxisAlignment: MainAxisAlignment.spaceBetween,
                        children: [
                          Text(
                            code,
                            style: const TextStyle(
                              fontSize: 17,
                              fontWeight: FontWeight.w800,
                              letterSpacing: 1.3,
                              color: _darkBg,
                            ),
                          ),
                          TextButton.icon(
                            onPressed: () {
                              Clipboard.setData(ClipboardData(text: code));
                              Navigator.of(ctx).pop();
                              _showSnack('Copied invite code $code');
                            },
                            style:
                                TextButton.styleFrom(foregroundColor: _orange),
                            icon: const Icon(IconsaxPlusLinear.add, size: 18),
                            label: const Text(
                              'Copy',
                              style: TextStyle(fontWeight: FontWeight.w700),
                            ),
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(height: 16),
                    TextField(
                      controller: friendCodeController,
                      textCapitalization: TextCapitalization.characters,
                      decoration: InputDecoration(
                        hintText: 'Enter friend\'s code (e.g. ROAM-1024)',
                        filled: true,
                        fillColor: _settingsSurface,
                        contentPadding: const EdgeInsets.symmetric(
                          horizontal: 16,
                          vertical: 14,
                        ),
                        border: OutlineInputBorder(
                          borderRadius: BorderRadius.circular(16),
                          borderSide: BorderSide.none,
                        ),
                      ),
                    ),
                    const SizedBox(height: 14),
                    FilledButton(
                      onPressed: () {
                        final entered = friendCodeController.text.trim();
                        Navigator.of(ctx).pop();
                        if (entered.isNotEmpty) {
                          _showSnack('Referral code $entered applied!');
                        }
                      },
                      style: FilledButton.styleFrom(
                        backgroundColor: _orange,
                        padding: const EdgeInsets.symmetric(vertical: 15),
                        shape: const StadiumBorder(),
                      ),
                      child: const Text(
                        'Apply Referral Code',
                        style: TextStyle(fontWeight: FontWeight.w700),
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        );
      },
    );
  }

  void _openHelpSheet() {
    showModalBottomSheet<void>(
      context: context,
      backgroundColor: Colors.white,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(32)),
      ),
      builder: (ctx) => SafeArea(
        child: Padding(
          padding: const EdgeInsets.fromLTRB(24, 18, 24, 26),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              const Text(
                'Help & Support',
                style: TextStyle(
                  fontSize: 19,
                  fontWeight: FontWeight.w800,
                  color: _darkBg,
                ),
              ),
              const SizedBox(height: 8),
              Text(
                'Need assistance with Mobile Money activation or connecting to a nearby Roamnet Wi-Fi router?',
                style: TextStyle(
                  fontSize: 13,
                  height: 1.4,
                  color: _darkBg.withValues(alpha: 0.65),
                ),
              ),
              const SizedBox(height: 16),
              _buildSettingsTile(
                icon: IconsaxPlusBold.call,
                iconColor: _orange,
                title: 'Support Hotline',
                subtitle: '+256 700 000 000 · 24/7 Toll-Free',
              ),
              _buildSettingsTile(
                icon: IconsaxPlusBold.routing_2,
                iconColor: const Color(0xFF10B981),
                title: 'How Smart Routing Works',
                subtitle: 'Roamnet connects you to the healthiest router automatically',
              ),
            ],
          ),
        ),
      ),
    );
  }

  Future<void> _openEditNameDialog() async {
    final controller =
        TextEditingController(text: widget.api.displayName ?? '');
    final updated = await showDialog<String>(
      context: context,
      builder: (ctx) => AlertDialog(
        backgroundColor: Colors.white,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(24)),
        title: const Text(
          'Edit Display Name',
          style: TextStyle(fontWeight: FontWeight.w800, fontSize: 18),
        ),
        content: TextField(
          controller: controller,
          keyboardType: TextInputType.name,
          textCapitalization: TextCapitalization.words,
          decoration: const InputDecoration(hintText: 'Your name'),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(ctx).pop(),
            child: const Text('Cancel'),
          ),
          FilledButton(
            onPressed: () => Navigator.of(ctx).pop(controller.text.trim()),
            style: FilledButton.styleFrom(backgroundColor: _orange),
            child: const Text('Save'),
          ),
        ],
      ),
    );
    if (updated != null && updated.isNotEmpty && mounted) {
      await widget.api.updateDisplayName(updated);
      if (mounted) setState(() {});
    }
  }

  String _formatCountdown(int? expiresAtUnix) {
    if (expiresAtUnix == null) return '00:00:00';
    final diff =
        expiresAtUnix - (DateTime.now().millisecondsSinceEpoch ~/ 1000);
    if (diff <= 0) return '00:00:00';
    final h = (diff ~/ 3600).toString().padLeft(2, '0');
    final m = ((diff % 3600) ~/ 60).toString().padLeft(2, '0');
    final s = (diff % 60).toString().padLeft(2, '0');
    return '$h:$m:$s';
  }

  void _showSnack(String msg) {
    if (!mounted) return;
    ScaffoldMessenger.of(context)
        .showSnackBar(SnackBar(content: Text(msg)));
  }

  void _selectTab(int index) {
    if (index == 2) {
      _goToPackages();
    } else {
      if (index == 1 && _nodes.isEmpty && !_loadingNodes) {
        _loadNodes();
      }
      setState(() => _tab = index);
    }
  }

  @override
  Widget build(BuildContext context) {
    final isDarkTab = _tab == 2;
    final bgColor = isDarkTab
        ? _darkBg
        : (_tab == 3 ? _settingsSurface : Colors.white);
    return Scaffold(
      backgroundColor: bgColor,
      extendBody: !isDarkTab,
      body: IndexedStack(
        index: _tab,
        children: [
          _buildHomeTab(),
          _buildNodesTab(),
          _buildPackagesTab(),
          _buildAccountTab(),
        ],
      ),
      bottomNavigationBar: isDarkTab ? null : _buildFloatingBottomNav(),
    );
  }

  Widget _buildTopBar({required bool onDark}) {
    final name = (widget.api.displayName ?? 'R').trim();
    final initial = name.isNotEmpty ? name[0].toUpperCase() : 'R';
    final activeLabel = _hasActiveSubscription
        ? (_subscription?.planName ?? 'ACTIVE')
        : 'GET PACKAGE';

    return Padding(
      padding: const EdgeInsets.fromLTRB(20, 12, 20, 8),
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          GestureDetector(
            onTap: () => _selectTab(3),
            child: Container(
              width: 44,
              height: 44,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                color: onDark ? _darkCard : const Color(0xFFFFF5F0),
                border: Border.all(
                  color: _orange.withValues(alpha: 0.45),
                  width: 1.4,
                ),
              ),
              alignment: Alignment.center,
              child: Text(
                initial,
                style: TextStyle(
                  fontWeight: FontWeight.w800,
                  fontSize: 16,
                  color: onDark ? Colors.white : _orange,
                ),
              ),
            ),
          ),
          GestureDetector(
            onTap: _goToPackages,
            child: Container(
              padding: const EdgeInsets.symmetric(horizontal: 18, vertical: 10),
              decoration: BoxDecoration(
                gradient: const LinearGradient(
                  colors: [Color(0xFFFBBF24), Color(0xFFF59E0B)],
                ),
                borderRadius: BorderRadius.circular(99),
                boxShadow: [
                  BoxShadow(
                    color: _amber.withValues(alpha: 0.28),
                    blurRadius: 14,
                    offset: const Offset(0, 4),
                  ),
                ],
              ),
              child: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  const Icon(
                    IconsaxPlusBold.crown_1,
                    size: 16,
                    color: _darkBg,
                  ),
                  const SizedBox(width: 6),
                  Text(
                    activeLabel.toUpperCase(),
                    style: const TextStyle(
                      fontSize: 11,
                      fontWeight: FontWeight.w800,
                      letterSpacing: 0.6,
                      color: _darkBg,
                    ),
                  ),
                ],
              ),
            ),
          ),
          GestureDetector(
            onTap: _showNotificationsSheet,
            child: Container(
              width: 44,
              height: 44,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                color: onDark ? Colors.white : const Color(0xFFF4F4F6),
              ),
              child: const Icon(
                IconsaxPlusLinear.notification,
                color: _darkBg,
                size: 20,
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildNodeBadge({required bool online}) {
    return Container(
      width: 38,
      height: 38,
      decoration: BoxDecoration(
        color: online
            ? _orange.withValues(alpha: 0.12)
            : Colors.black.withValues(alpha: 0.05),
        shape: BoxShape.circle,
      ),
      alignment: Alignment.center,
      child: Icon(
        IconsaxPlusBold.wifi,
        size: 18,
        color: online ? _orange : Colors.black38,
      ),
    );
  }

  Widget _buildHomeTab() {
    final vpn = _vpn;
    final connected = vpn != null;
    final expiresAt = vpn?.expiresAt ?? _subscription?.expiresAt;
    final activeSite = vpn?.exitRouterSite ?? 'Automatic';
    final routerTag = vpn != null
        ? 'CONNECTED · ${vpn.exitRouterName.toUpperCase()}'
        : 'AUTO-SELECT NEAREST ROUTER';

    final activePlan = _plans.isNotEmpty
        ? _plans[_selectedPlanIndex.clamp(0, _plans.length - 1)]
        : null;
    final downSpeed =
        connected ? (activePlan?.formattedSpeed ?? '25 Mbps') : '0.0 Mb/s';
    final upSpeed = connected ? 'Unlimited' : '0.0 Mb/s';

    return Container(
      color: _darkBg,
      child: CustomPaint(
        painter: _DotMatrixPainter(),
        child: SafeArea(
          bottom: false,
          child: Column(
            children: [
              _buildTopBar(onDark: true),
              const SizedBox(height: 18),
              Text(
                routerTag,
                style: TextStyle(
                  color: Colors.white.withValues(alpha: 0.58),
                  fontSize: 12,
                  fontWeight: FontWeight.w600,
                  letterSpacing: 1.1,
                ),
              ),
              const SizedBox(height: 6),
              Text(
                activeSite,
                style: const TextStyle(
                  color: Colors.white,
                  fontSize: 26,
                  fontWeight: FontWeight.w800,
                  letterSpacing: -0.5,
                ),
              ),
              const SizedBox(height: 6),
              RichText(
                text: TextSpan(
                  style: const TextStyle(fontSize: 13),
                  children: [
                    TextSpan(
                      text: 'Status: ',
                      style: TextStyle(
                        color: Colors.white.withValues(alpha: 0.7),
                      ),
                    ),
                    TextSpan(
                      text: connected ? 'Connected' : 'Disconnected',
                      style: TextStyle(
                        fontWeight: FontWeight.w700,
                        color: connected ? const Color(0xFF4ADE80) : _coral,
                      ),
                    ),
                  ],
                ),
              ),
              const SizedBox(height: 20),
              Expanded(
                child: SizedBox.expand(
                  child: Stack(
                    alignment: Alignment.topCenter,
                    children: [
                      Positioned.fill(
                        top: 84,
                        child: Container(
                          decoration: const BoxDecoration(
                            color: Colors.white,
                            borderRadius: BorderRadius.vertical(
                              top: Radius.circular(36),
                            ),
                          ),
                          child: SingleChildScrollView(
                            padding:
                                const EdgeInsets.fromLTRB(22, 108, 22, 110),
                            child: Column(
                              children: [
                                Row(
                                  children: [
                                    Expanded(
                                      child: _buildMetricCard(
                                        label: 'SPEED',
                                        value: downSpeed,
                                        accent: _coral,
                                        icon: IconsaxPlusBold.arrow_circle_down,
                                      ),
                                    ),
                                    const SizedBox(width: 14),
                                    Expanded(
                                      child: _buildMetricCard(
                                        label: 'DATA CAP',
                                        value: upSpeed,
                                        accent: _amber,
                                        icon: IconsaxPlusBold.arrow_circle_up,
                                      ),
                                    ),
                                  ],
                                ),
                                const SizedBox(height: 18),
                                GestureDetector(
                                  onTap: () => _selectTab(1),
                                  child: Container(
                                    height: 62,
                                    padding: const EdgeInsets.symmetric(
                                      horizontal: 16,
                                    ),
                                    decoration: BoxDecoration(
                                      color: Colors.white,
                                      borderRadius: BorderRadius.circular(31),
                                      border: Border.all(
                                        color: _amber.withValues(alpha: 0.65),
                                        width: 1.3,
                                      ),
                                      boxShadow: [
                                        BoxShadow(
                                          color: Colors.black
                                              .withValues(alpha: 0.04),
                                          blurRadius: 14,
                                          offset: const Offset(0, 6),
                                        ),
                                      ],
                                    ),
                                    child: Row(
                                      children: [
                                        _buildNodeBadge(online: true),
                                        const SizedBox(width: 12),
                                        Expanded(
                                          child: Column(
                                            mainAxisAlignment:
                                                MainAxisAlignment.center,
                                            crossAxisAlignment:
                                                CrossAxisAlignment.start,
                                            children: [
                                              Text(
                                                vpn != null
                                                    ? vpn.exitRouterSite
                                                    : 'Auto-Select Nearest Router',
                                                maxLines: 1,
                                                overflow: TextOverflow.ellipsis,
                                                style: const TextStyle(
                                                  fontWeight: FontWeight.w700,
                                                  fontSize: 14.5,
                                                  color: _darkBg,
                                                ),
                                              ),
                                              Text(
                                                vpn != null
                                                    ? 'Routed via ${vpn.exitRouterName}'
                                                    : 'Optimal signal chosen automatically',
                                                maxLines: 1,
                                                overflow: TextOverflow.ellipsis,
                                                style: TextStyle(
                                                  fontSize: 11.5,
                                                  color: _darkBg.withValues(
                                                    alpha: 0.55,
                                                  ),
                                                ),
                                              ),
                                            ],
                                          ),
                                        ),
                                        const _SignalBars(bars: 4),
                                        const SizedBox(width: 12),
                                        Container(
                                          width: 18,
                                          height: 18,
                                          padding: const EdgeInsets.all(3.5),
                                          decoration: BoxDecoration(
                                            shape: BoxShape.circle,
                                            border: Border.all(
                                              color: _orange
                                                  .withValues(alpha: 0.35),
                                            ),
                                          ),
                                          child: const DecoratedBox(
                                            decoration: BoxDecoration(
                                              color: _orange,
                                              shape: BoxShape.circle,
                                            ),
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
                      ),
                      GestureDetector(
                        key: const ValueKey('connect_power_button'),
                        onTap: _connecting ? null : _handleConnectTap,
                        child: Container(
                          width: 168,
                          height: 168,
                          padding: const EdgeInsets.all(13),
                          decoration: BoxDecoration(
                            shape: BoxShape.circle,
                            gradient: LinearGradient(
                              begin: Alignment.topLeft,
                              end: Alignment.bottomRight,
                              colors: connected
                                  ? const [Color(0xFF22C55E), Color(0xFF10B981)]
                                  : const [_amber, _orange],
                            ),
                            boxShadow: [
                              BoxShadow(
                                color: (connected
                                        ? const Color(0xFF22C55E)
                                        : _orange)
                                    .withValues(alpha: 0.32),
                                blurRadius: 26,
                                offset: const Offset(0, 10),
                              ),
                            ],
                          ),
                          child: Container(
                            decoration: const BoxDecoration(
                              color: Colors.white,
                              shape: BoxShape.circle,
                            ),
                            child: Center(
                              child: _connecting
                                  ? const CircularProgressIndicator(
                                      color: _orange,
                                    )
                                  : Column(
                                      mainAxisSize: MainAxisSize.min,
                                      children: [
                                        CustomPaint(
                                          size: const Size(28, 28),
                                          painter: _PowerSymbolPainter(
                                            color: connected
                                                ? const Color(0xFF16A34A)
                                                : _orange,
                                          ),
                                        ),
                                        const SizedBox(height: 8),
                                        Text(
                                          connected ? 'STOP' : 'CONNECT',
                                          style: const TextStyle(
                                            fontSize: 13,
                                            fontWeight: FontWeight.w800,
                                            letterSpacing: 1.0,
                                            color: _darkBg,
                                          ),
                                        ),
                                        const SizedBox(height: 4),
                                        Text(
                                          _formatCountdown(expiresAt),
                                          style: TextStyle(
                                            fontSize: 13,
                                            fontWeight: FontWeight.w600,
                                            color: _darkBg
                                                .withValues(alpha: 0.45),
                                          ),
                                        ),
                                      ],
                                    ),
                            ),
                          ),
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
    );
  }

  Widget _buildMetricCard({
    required String label,
    required String value,
    required Color accent,
    required IconData icon,
  }) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 16),
      decoration: BoxDecoration(
        color: Colors.white,
        borderRadius: BorderRadius.circular(20),
        border: Border.all(color: accent.withValues(alpha: 0.65), width: 1.4),
      ),
      child: Row(
        children: [
          Icon(icon, size: 26, color: accent),
          const SizedBox(width: 10),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  label,
                  style: TextStyle(
                    fontSize: 10,
                    fontWeight: FontWeight.w700,
                    letterSpacing: 0.5,
                    color: _darkBg.withValues(alpha: 0.45),
                  ),
                ),
                const SizedBox(height: 3),
                Text(
                  value,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(
                    fontSize: 15,
                    fontWeight: FontWeight.w800,
                    color: _darkBg,
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildNodesTab() {
    final activeRouterName = _vpn?.exitRouterName;

    return SafeArea(
      bottom: false,
      child: Column(
        children: [
          _buildTopBar(onDark: false),
          Expanded(
            child: RefreshIndicator(
              color: _orange,
              onRefresh: _loadNodes,
              child: ListView(
                padding: const EdgeInsets.fromLTRB(22, 14, 22, 110),
                children: [
                  Container(
                    padding: const EdgeInsets.all(16),
                    decoration: BoxDecoration(
                      color: const Color(0xFFFFF5F0),
                      borderRadius: BorderRadius.circular(22),
                      border: Border.all(color: _orange.withValues(alpha: 0.3)),
                    ),
                    child: Row(
                      children: [
                        Container(
                          width: 40,
                          height: 40,
                          decoration: const BoxDecoration(
                            color: _orange,
                            shape: BoxShape.circle,
                          ),
                          child: const Icon(
                            IconsaxPlusBold.routing_2,
                            color: Colors.white,
                            size: 20,
                          ),
                        ),
                        const SizedBox(width: 12),
                        Expanded(
                          child: Column(
                            crossAxisAlignment: CrossAxisAlignment.start,
                            children: [
                              const Text(
                                'Automatic Smart Routing',
                                style: TextStyle(
                                  fontWeight: FontWeight.w800,
                                  fontSize: 14.5,
                                  color: _darkBg,
                                ),
                              ),
                              const SizedBox(height: 2),
                              Text(
                                'Roamnet automatically connects you to the healthiest nearby router.',
                                style: TextStyle(
                                  fontSize: 12,
                                  color: _darkBg.withValues(alpha: 0.65),
                                ),
                              ),
                            ],
                          ),
                        ),
                      ],
                    ),
                  ),
                  const SizedBox(height: 20),
                  const Text(
                    'Registered Roamnet Routers',
                    style: TextStyle(
                      fontSize: 15,
                      fontWeight: FontWeight.w800,
                      color: _darkBg,
                    ),
                  ),
                  const SizedBox(height: 12),
                  if (_loadingNodes)
                    const Padding(
                      padding: EdgeInsets.symmetric(vertical: 28),
                      child: Center(
                        child: CircularProgressIndicator(color: _orange),
                      ),
                    )
                  else if (_nodes.isEmpty)
                    Padding(
                      padding: const EdgeInsets.symmetric(vertical: 24),
                      child: Text(
                        'Pull down to refresh live routers from Roamnet.',
                        style: TextStyle(
                          color: _darkBg.withValues(alpha: 0.6),
                        ),
                      ),
                    )
                  else
                    ..._nodes.map((node) {
                      final isConnectedHere =
                          activeRouterName != null &&
                          activeRouterName == node.name;
                      return Padding(
                        padding: const EdgeInsets.only(bottom: 12),
                        child: Container(
                          height: 64,
                          padding: const EdgeInsets.symmetric(horizontal: 16),
                          decoration: BoxDecoration(
                            color: Colors.white,
                            borderRadius: BorderRadius.circular(32),
                            border: Border.all(
                              color: isConnectedHere
                                  ? const Color(0xFF16A34A)
                                  : Colors.black.withValues(alpha: 0.08),
                              width: isConnectedHere ? 1.5 : 1.0,
                            ),
                            boxShadow: [
                              BoxShadow(
                                color: Colors.black.withValues(alpha: 0.03),
                                blurRadius: 12,
                                offset: const Offset(0, 4),
                              ),
                            ],
                          ),
                          child: Row(
                            children: [
                              _buildNodeBadge(online: node.isOnline),
                              const SizedBox(width: 12),
                              Expanded(
                                child: Column(
                                  mainAxisAlignment: MainAxisAlignment.center,
                                  crossAxisAlignment: CrossAxisAlignment.start,
                                  children: [
                                    Text(
                                      node.site.isNotEmpty
                                          ? node.site
                                          : node.name,
                                      style: const TextStyle(
                                        fontWeight: FontWeight.w700,
                                        fontSize: 14,
                                        color: _darkBg,
                                      ),
                                    ),
                                    Text(
                                      '${node.name} · ${node.isOnline ? 'Online' : 'Offline'}',
                                      style: TextStyle(
                                        fontSize: 11.5,
                                        color: _darkBg.withValues(alpha: 0.52),
                                      ),
                                    ),
                                  ],
                                ),
                              ),
                              _SignalBars(bars: node.isOnline ? 4 : 0),
                              const SizedBox(width: 10),
                              if (isConnectedHere)
                                Container(
                                  padding: const EdgeInsets.symmetric(
                                    horizontal: 9,
                                    vertical: 4,
                                  ),
                                  decoration: BoxDecoration(
                                    color: const Color(0xFF16A34A)
                                        .withValues(alpha: 0.14),
                                    borderRadius: BorderRadius.circular(99),
                                  ),
                                  child: const Text(
                                    'ACTIVE',
                                    style: TextStyle(
                                      fontSize: 10,
                                      fontWeight: FontWeight.w800,
                                      color: Color(0xFF16A34A),
                                    ),
                                  ),
                                )
                              else
                                Icon(
                                  Icons.circle,
                                  size: 10,
                                  color: node.isOnline
                                      ? const Color(0xFF10B981)
                                      : Colors.black26,
                                ),
                            ],
                          ),
                        ),
                      );
                    }),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }

  (String, String) _splitDuration(int durationSeconds) {
    final hours = (durationSeconds / 3600).round();
    if (hours < 24) {
      return ('$hours', hours == 1 ? 'Hour' : 'Hours');
    }
    final days = (hours / 24).round();
    if (days % 30 == 0 && days >= 30) {
      final months = days ~/ 30;
      return ('$months', months == 1 ? 'Month' : 'Months');
    }
    return ('$days', days == 1 ? 'Day' : 'Days');
  }

  Widget _buildPackagesTab() {
    final selectedPlan = _plans.isNotEmpty
        ? _plans[_selectedPlanIndex.clamp(0, _plans.length - 1)]
        : null;

    return Container(
      color: _darkBg,
      child: SafeArea(
        bottom: false,
        child: _loadingPlans
            ? const Center(
                child: CircularProgressIndicator(color: _orange),
              )
            : RefreshIndicator(
                color: _orange,
                onRefresh: _loadPlans,
                child: ListView(
                  padding: const EdgeInsets.fromLTRB(22, 12, 22, 28),
                  children: [
                    Align(
                      alignment: Alignment.centerLeft,
                      child: GestureDetector(
                        onTap: () => setState(() => _tab = 0),
                        child: Container(
                          width: 38,
                          height: 38,
                          decoration: const BoxDecoration(
                            color: _darkCard,
                            shape: BoxShape.circle,
                          ),
                          child: const Icon(
                            IconsaxPlusBold.close_circle,
                            color: Colors.white,
                            size: 20,
                          ),
                        ),
                      ),
                    ),
                    const SizedBox(height: 6),
                    Center(
                      child: Stack(
                        clipBehavior: Clip.none,
                        alignment: Alignment.center,
                        children: [
                          Positioned(
                            left: -26,
                            top: 8,
                            child: Container(
                              width: 14,
                              height: 14,
                              decoration: const BoxDecoration(
                                color: _coral,
                                shape: BoxShape.circle,
                              ),
                            ),
                          ),
                          Positioned(
                            right: -24,
                            top: 12,
                            child: Container(
                              width: 12,
                              height: 12,
                              decoration: const BoxDecoration(
                                color: _amber,
                                shape: BoxShape.circle,
                              ),
                            ),
                          ),
                          Container(
                            width: 74,
                            height: 74,
                            decoration: BoxDecoration(
                              shape: BoxShape.circle,
                              gradient: const LinearGradient(
                                begin: Alignment.topLeft,
                                end: Alignment.bottomRight,
                                colors: [_amber, _orange],
                              ),
                              boxShadow: [
                                BoxShadow(
                                  color: _orange.withValues(alpha: 0.35),
                                  blurRadius: 22,
                                  offset: const Offset(0, 8),
                                ),
                              ],
                            ),
                            child: const Icon(
                              IconsaxPlusBold.crown_1,
                              color: Colors.white,
                              size: 34,
                            ),
                          ),
                        ],
                      ),
                    ),
                    const SizedBox(height: 18),
                    const Text(
                      'GET PACKAGE',
                      textAlign: TextAlign.center,
                      style: TextStyle(
                        color: Colors.white,
                        fontSize: 22,
                        fontWeight: FontWeight.w800,
                        letterSpacing: 0.6,
                      ),
                    ),
                    const SizedBox(height: 6),
                    Text(
                      'Unlimited Data & Auto-Connect Across All Routers',
                      textAlign: TextAlign.center,
                      style: TextStyle(
                        color: Colors.white.withValues(alpha: 0.68),
                        fontSize: 13,
                      ),
                    ),
                    const SizedBox(height: 22),
                    if (_plans.isEmpty)
                      Padding(
                        padding: const EdgeInsets.symmetric(vertical: 28),
                        child: Text(
                          'Tap below to refresh available packages.',
                          textAlign: TextAlign.center,
                          style: TextStyle(
                            color: Colors.white.withValues(alpha: 0.68),
                          ),
                        ),
                      )
                    else
                      ...List.generate(_plans.length, (i) {
                        final plan = _plans[i];
                        final selected = i == _selectedPlanIndex;
                        final isPopular =
                            i == (_plans.length > 1 ? 1 : 0);
                        final (numStr, unitStr) =
                            _splitDuration(plan.durationSeconds);

                        return Padding(
                          padding: EdgeInsets.only(
                            bottom: isPopular ? 18 : 12,
                          ),
                          child: GestureDetector(
                            onTap: () =>
                                setState(() => _selectedPlanIndex = i),
                            child: Stack(
                              clipBehavior: Clip.none,
                              alignment: Alignment.bottomCenter,
                              children: [
                                Container(
                                  padding: const EdgeInsets.symmetric(
                                    horizontal: 18,
                                    vertical: 16,
                                  ),
                                  decoration: BoxDecoration(
                                    color: _darkCard,
                                    borderRadius: BorderRadius.circular(20),
                                    border: Border.all(
                                      color: selected
                                          ? _amber
                                          : Colors.white
                                              .withValues(alpha: 0.06),
                                      width: selected ? 1.5 : 1.0,
                                    ),
                                  ),
                                  child: Row(
                                    children: [
                                      Container(
                                        width: 18,
                                        height: 18,
                                        padding: const EdgeInsets.all(3.5),
                                        decoration: BoxDecoration(
                                          shape: BoxShape.circle,
                                          border: Border.all(
                                            color: selected
                                                ? _orange
                                                : Colors.white24,
                                          ),
                                        ),
                                        child: selected
                                            ? const DecoratedBox(
                                                decoration: BoxDecoration(
                                                  color: _orange,
                                                  shape: BoxShape.circle,
                                                ),
                                              )
                                            : null,
                                      ),
                                      const SizedBox(width: 14),
                                      Text(
                                        numStr,
                                        style: const TextStyle(
                                          color: Colors.white,
                                          fontSize: 24,
                                          fontWeight: FontWeight.w800,
                                        ),
                                      ),
                                      const SizedBox(width: 12),
                                      Expanded(
                                        child: Column(
                                          crossAxisAlignment:
                                              CrossAxisAlignment.start,
                                          children: [
                                            Text(
                                              '$unitStr · ${plan.name}',
                                              maxLines: 1,
                                              overflow: TextOverflow.ellipsis,
                                              style: const TextStyle(
                                                color: Colors.white,
                                                fontSize: 14,
                                                fontWeight: FontWeight.w700,
                                              ),
                                            ),
                                            const SizedBox(height: 2),
                                            Text(
                                              'Unlimited · ${plan.formattedSpeed}',
                                              style: TextStyle(
                                                color: Colors.white
                                                    .withValues(alpha: 0.5),
                                                fontSize: 12,
                                              ),
                                            ),
                                          ],
                                        ),
                                      ),
                                      Text(
                                        plan.formattedPrice,
                                        style: const TextStyle(
                                          color: Colors.white,
                                          fontSize: 16,
                                          fontWeight: FontWeight.w800,
                                        ),
                                      ),
                                    ],
                                  ),
                                ),
                                if (isPopular)
                                  Positioned(
                                    bottom: -10,
                                    child: Container(
                                      padding: const EdgeInsets.symmetric(
                                        horizontal: 12,
                                        vertical: 3,
                                      ),
                                      decoration: BoxDecoration(
                                        color: _amber,
                                        borderRadius: BorderRadius.circular(99),
                                      ),
                                      child: const Text(
                                        'MOST POPULAR',
                                        style: TextStyle(
                                          fontSize: 9,
                                          fontWeight: FontWeight.w800,
                                          letterSpacing: 0.5,
                                          color: _darkBg,
                                        ),
                                      ),
                                    ),
                                  ),
                              ],
                            ),
                          ),
                        );
                      }),
                    const SizedBox(height: 12),
                    _buildBenefitRow('Unlimited data with zero GB caps'),
                    _buildBenefitRow('Automatic routing to nearest router'),
                    _buildBenefitRow('Instant MTN MoMo & Airtel Money'),
                    _buildBenefitRow('Encrypted WireGuard tunnel security'),
                    const SizedBox(height: 22),
                    SizedBox(
                      height: 54,
                      child: DecoratedBox(
                        decoration: BoxDecoration(
                          gradient: const LinearGradient(
                            colors: [_orange, _amber],
                          ),
                          borderRadius: BorderRadius.circular(27),
                          boxShadow: [
                            BoxShadow(
                              color: _orange.withValues(alpha: 0.35),
                              blurRadius: 18,
                              offset: const Offset(0, 6),
                            ),
                          ],
                        ),
                        child: ElevatedButton(
                          key: const ValueKey('buy_package_button'),
                          onPressed: selectedPlan == null
                              ? _loadPlans
                              : () => _openMobileMoneySheet(selectedPlan),
                          style: ElevatedButton.styleFrom(
                            backgroundColor: Colors.transparent,
                            shadowColor: Colors.transparent,
                            foregroundColor: Colors.white,
                            shape: const StadiumBorder(),
                          ),
                          child: Text(
                            selectedPlan == null
                                ? 'Reload Packages'
                                : 'Buy Package · ${selectedPlan.formattedPrice}',
                            style: const TextStyle(
                              fontSize: 15,
                              fontWeight: FontWeight.w700,
                            ),
                          ),
                        ),
                      ),
                    ),
                  ],
                ),
              ),
      ),
    );
  }

  Widget _buildBenefitRow(String text) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 5),
      child: Row(
        children: [
          const Icon(
            IconsaxPlusBold.tick_circle,
            size: 19,
            color: _orange,
          ),
          const SizedBox(width: 10),
          Expanded(
            child: Text(
              text,
              style: TextStyle(
                color: Colors.white.withValues(alpha: 0.85),
                fontSize: 13,
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildAccountTab() {
    final trimmedName = (widget.api.displayName ?? '').trim();
    final initial =
        trimmedName.isNotEmpty ? trimmedName[0].toUpperCase() : 'R';
    final phone = widget.api.phoneOrEmail ?? '—';
    final carrier = detectUgandaCarrier(phone);
    final onlineCount = _nodes.where((n) => n.isOnline).length;

    return SafeArea(
      bottom: false,
      child: ListView(
        padding: const EdgeInsets.fromLTRB(20, 16, 20, 115),
        children: [
          const Text(
            'Settings',
            style: TextStyle(
              fontSize: 24,
              fontWeight: FontWeight.w800,
              color: _darkBg,
            ),
          ),
          const SizedBox(height: 16),
          // Profile header card
          Container(
            padding: const EdgeInsets.all(16),
            decoration: BoxDecoration(
              color: Colors.white,
              borderRadius: BorderRadius.circular(22),
              boxShadow: [
                BoxShadow(
                  color: Colors.black.withValues(alpha: 0.03),
                  blurRadius: 14,
                  offset: const Offset(0, 4),
                ),
              ],
            ),
            child: Row(
              children: [
                CircleAvatar(
                  radius: 26,
                  backgroundColor: _orange,
                  child: Text(
                    initial,
                    style: const TextStyle(
                      color: Colors.white,
                      fontWeight: FontWeight.w800,
                      fontSize: 20,
                    ),
                  ),
                ),
                const SizedBox(width: 14),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      Text(
                        trimmedName.isNotEmpty
                            ? trimmedName
                            : 'Roamnet Customer',
                        style: const TextStyle(
                          fontSize: 16,
                          fontWeight: FontWeight.w800,
                          color: _darkBg,
                        ),
                      ),
                      const SizedBox(height: 4),
                      Row(
                        children: [
                          Flexible(
                            child: Text(
                              phone,
                              overflow: TextOverflow.ellipsis,
                              style: TextStyle(
                                fontSize: 13,
                                color: _darkBg.withValues(alpha: 0.6),
                              ),
                            ),
                          ),
                          if (carrier == UgandaCarrier.mtn ||
                              carrier == UgandaCarrier.airtel) ...[
                            const SizedBox(width: 8),
                            CarrierBadge(carrier: carrier),
                          ],
                        ],
                      ),
                    ],
                  ),
                ),
                IconButton(
                  onPressed: _openEditNameDialog,
                  icon: const Icon(
                    IconsaxPlusLinear.user_edit,
                    size: 20,
                    color: _darkBg,
                  ),
                ),
              ],
            ),
          ),
          const SizedBox(height: 14),
          // Referral banner card
          GestureDetector(
            onTap: _openReferralSheet,
            child: Container(
              padding: const EdgeInsets.all(16),
              decoration: BoxDecoration(
                gradient: const LinearGradient(
                  colors: [_orange, _amber],
                ),
                borderRadius: BorderRadius.circular(22),
              ),
              child: Row(
                children: [
                  Container(
                    width: 42,
                    height: 42,
                    decoration: BoxDecoration(
                      color: Colors.white.withValues(alpha: 0.2),
                      shape: BoxShape.circle,
                    ),
                    child: const Icon(
                      IconsaxPlusBold.gift,
                      color: Colors.white,
                      size: 22,
                    ),
                  ),
                  const SizedBox(width: 12),
                  Expanded(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        const Text(
                          'Invite a Friend',
                          style: TextStyle(
                            color: Colors.white,
                            fontWeight: FontWeight.w800,
                            fontSize: 15,
                          ),
                        ),
                        Text(
                          'Code: ${_referralCode()} · Tap to share',
                          style: TextStyle(
                            color: Colors.white.withValues(alpha: 0.9),
                            fontSize: 12.5,
                          ),
                        ),
                      ],
                    ),
                  ),
                  const Icon(
                    IconsaxPlusLinear.arrow_right_3,
                    color: Colors.white,
                    size: 18,
                  ),
                ],
              ),
            ),
          ),
          const SizedBox(height: 20),
          _buildSectionHeader('CONNECTION'),
          _buildSettingsGroup([
            _buildSettingsTile(
              icon: IconsaxPlusBold.crown_1,
              iconColor: _amber,
              title: 'Active Package',
              subtitle: _hasActiveSubscription
                  ? (_subscription?.planName ?? 'Active')
                  : 'No active package · Tap to choose',
              onTap: _goToPackages,
            ),
            _buildSettingsSwitchTile(
              icon: IconsaxPlusBold.flash_1,
              iconColor: _orange,
              title: 'Auto-connect on launch',
              subtitle: 'Automatically queue nearest router',
              value: _autoConnectPref,
              onChanged: (v) {
                setState(() => _autoConnectPref = v);
                _saveBoolPref('roamnet_pref_autoconnect', v);
              },
            ),
            _buildSettingsTile(
              icon: IconsaxPlusBold.routing_2,
              iconColor: const Color(0xFF10B981),
              title: 'Smart Router Selection',
              subtitle: _nodes.isEmpty
                  ? 'Automatic · Nearest signal'
                  : 'Automatic · $onlineCount online routers',
              onTap: () => _selectTab(1),
            ),
          ]),
          const SizedBox(height: 18),
          _buildSectionHeader('BILLING & ALERTS'),
          _buildSettingsGroup([
            _buildSettingsTile(
              icon: IconsaxPlusBold.card_tick_1,
              iconColor: _orange,
              title: 'Payment History & Receipts',
              subtitle: _receipts.isEmpty
                  ? 'View Mobile Money transactions'
                  : '${_receipts.length} recent activation${_receipts.length == 1 ? '' : 's'}',
              onTap: _showNotificationsSheet,
            ),
            _buildSettingsSwitchTile(
              icon: IconsaxPlusBold.notification,
              iconColor: const Color(0xFF6366F1),
              title: 'Package expiry alerts',
              subtitle: 'Notify before duration runs out',
              value: _expiryAlertsPref,
              onChanged: (v) {
                setState(() => _expiryAlertsPref = v);
                _saveBoolPref('roamnet_pref_expiry_alerts', v);
              },
            ),
          ]),
          const SizedBox(height: 18),
          _buildSectionHeader('SUPPORT & ACCOUNT'),
          _buildSettingsGroup([
            _buildSettingsTile(
              icon: IconsaxPlusBold.call,
              iconColor: _orange,
              title: 'Help & Support',
              subtitle: '24/7 assistance & connection help',
              onTap: _openHelpSheet,
            ),
            _buildSettingsTile(
              icon: IconsaxPlusBold.shield_tick,
              iconColor: const Color(0xFF0EA5E9),
              title: 'Roamnet WireGuard Security',
              subtitle: 'Version 1.0.0 · Session kept active',
            ),
            _buildSettingsTile(
              icon: IconsaxPlusLinear.logout_1,
              iconColor: Colors.redAccent,
              title: 'Sign out',
              titleColor: Colors.redAccent,
              subtitle: 'Disconnect and clear saved login',
              onTap: () {
                widget.api.signOut();
                widget.onSignedOut();
              },
            ),
          ]),
        ],
      ),
    );
  }

  Widget _buildSectionHeader(String title) {
    return Padding(
      padding: const EdgeInsets.only(left: 6, bottom: 8),
      child: Text(
        title,
        style: TextStyle(
          fontSize: 11.5,
          fontWeight: FontWeight.w800,
          letterSpacing: 0.9,
          color: _darkBg.withValues(alpha: 0.45),
        ),
      ),
    );
  }

  Widget _buildSettingsGroup(List<Widget> children) {
    return DecoratedBox(
      decoration: BoxDecoration(
        borderRadius: BorderRadius.circular(20),
        boxShadow: [
          BoxShadow(
            color: Colors.black.withValues(alpha: 0.025),
            blurRadius: 12,
            offset: const Offset(0, 4),
          ),
        ],
      ),
      child: Material(
        color: Colors.white,
        borderRadius: BorderRadius.circular(20),
        clipBehavior: Clip.antiAlias,
        child: Column(
          children: List.generate(children.length * 2 - 1, (i) {
            if (i.isOdd) {
              return Divider(
                height: 1,
                indent: 62,
                endIndent: 16,
                color: Colors.black.withValues(alpha: 0.06),
              );
            }
            return children[i ~/ 2];
          }),
        ),
      ),
    );
  }

  Widget _buildSettingsTile({
    required IconData icon,
    required Color iconColor,
    required String title,
    required String subtitle,
    Color? titleColor,
    VoidCallback? onTap,
  }) {
    return ListTile(
      onTap: onTap,
      contentPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
      leading: Container(
        width: 38,
        height: 38,
        decoration: BoxDecoration(
          color: iconColor.withValues(alpha: 0.12),
          borderRadius: BorderRadius.circular(11),
        ),
        child: Icon(icon, color: iconColor, size: 19),
      ),
      title: Text(
        title,
        style: TextStyle(
          fontSize: 14.5,
          fontWeight: FontWeight.w700,
          color: titleColor ?? _darkBg,
        ),
      ),
      subtitle: Text(
        subtitle,
        style: TextStyle(
          fontSize: 12,
          color: _darkBg.withValues(alpha: 0.55),
        ),
      ),
      trailing: onTap != null
          ? Icon(
              IconsaxPlusLinear.arrow_right_3,
              size: 17,
              color: _darkBg.withValues(alpha: 0.4),
            )
          : null,
    );
  }

  Widget _buildSettingsSwitchTile({
    required IconData icon,
    required Color iconColor,
    required String title,
    required String subtitle,
    required bool value,
    required ValueChanged<bool> onChanged,
  }) {
    return ListTile(
      contentPadding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
      leading: Container(
        width: 38,
        height: 38,
        decoration: BoxDecoration(
          color: iconColor.withValues(alpha: 0.12),
          borderRadius: BorderRadius.circular(11),
        ),
        child: Icon(icon, color: iconColor, size: 19),
      ),
      title: Text(
        title,
        style: const TextStyle(
          fontSize: 14.5,
          fontWeight: FontWeight.w700,
          color: _darkBg,
        ),
      ),
      subtitle: Text(
        subtitle,
        style: TextStyle(
          fontSize: 12,
          color: _darkBg.withValues(alpha: 0.55),
        ),
      ),
      trailing: Switch.adaptive(
        value: value,
        activeTrackColor: _orange,
        onChanged: onChanged,
      ),
    );
  }

  Widget _buildFloatingBottomNav() {
    const items = [
      (IconsaxPlusBold.home_2, IconsaxPlusLinear.home_2, 'Home'),
      (IconsaxPlusBold.global, IconsaxPlusLinear.global, 'Routers'),
      (IconsaxPlusBold.flash_1, IconsaxPlusLinear.flash_1, 'Packages'),
      (IconsaxPlusBold.setting_2, IconsaxPlusLinear.setting_2, 'Settings'),
    ];

    return SafeArea(
      top: false,
      child: Padding(
        padding: const EdgeInsets.fromLTRB(20, 0, 20, 14),
        child: Container(
          height: 64,
          padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 8),
          decoration: BoxDecoration(
            color: _tab == 2 ? _darkCard : _darkBg,
            borderRadius: BorderRadius.circular(36),
            boxShadow: [
              BoxShadow(
                color: Colors.black.withValues(alpha: 0.22),
                blurRadius: 20,
                offset: const Offset(0, 8),
              ),
            ],
          ),
          child: Row(
            mainAxisAlignment: MainAxisAlignment.spaceBetween,
            children: List.generate(items.length, (i) {
              final selected = _tab == i;
              final (boldIcon, linearIcon, label) = items[i];
              return GestureDetector(
                onTap: () => _selectTab(i),
                behavior: HitTestBehavior.opaque,
                child: AnimatedContainer(
                  duration: const Duration(milliseconds: 220),
                  curve: Curves.easeOutCubic,
                  padding: EdgeInsets.symmetric(
                    horizontal: selected ? 18 : 14,
                    vertical: 10,
                  ),
                  decoration: BoxDecoration(
                    color: selected ? Colors.white : Colors.transparent,
                    borderRadius: BorderRadius.circular(28),
                  ),
                  child: Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      Icon(
                        selected ? boldIcon : linearIcon,
                        size: 20,
                        color: selected ? _orange : Colors.white,
                      ),
                      if (selected) ...[
                        const SizedBox(width: 8),
                        Text(
                          label,
                          style: const TextStyle(
                            fontSize: 13,
                            fontWeight: FontWeight.w800,
                            color: _darkBg,
                          ),
                        ),
                      ],
                    ],
                  ),
                ),
              );
            }),
          ),
        ),
      ),
    );
  }
}

class _SignalBars extends StatelessWidget {
  const _SignalBars({required this.bars});

  final int bars;

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.end,
      children: List.generate(4, (i) {
        final active = i < bars;
        return Container(
          width: 3.2,
          height: 6.0 + (i * 3.5),
          margin: const EdgeInsets.symmetric(horizontal: 1.1),
          decoration: BoxDecoration(
            color: active
                ? const Color(0xFF10B981)
                : const Color(0xFFE5E7EB),
            borderRadius: BorderRadius.circular(2),
          ),
        );
      }),
    );
  }
}

class _PowerSymbolPainter extends CustomPainter {
  _PowerSymbolPainter({required this.color});

  final Color color;

  @override
  void paint(Canvas canvas, Size size) {
    final stroke = Paint()
      ..color = color
      ..style = PaintingStyle.stroke
      ..strokeWidth = 2.6
      ..strokeCap = StrokeCap.round;

    final center = Offset(size.width / 2, size.height * 0.54);
    final radius = size.width * 0.36;

    canvas.drawArc(
      Rect.fromCircle(center: center, radius: radius),
      -1.05,
      4.24,
      false,
      stroke,
    );

    canvas.drawLine(
      Offset(size.width / 2, size.height * 0.12),
      Offset(size.width / 2, size.height * 0.48),
      stroke,
    );
  }

  @override
  bool shouldRepaint(covariant _PowerSymbolPainter oldDelegate) =>
      oldDelegate.color != color;
}

class _DotMatrixPainter extends CustomPainter {
  @override
  void paint(Canvas canvas, Size size) {
    final paint = Paint()..color = Colors.white.withValues(alpha: 0.05);
    const spacing = 26.0;
    for (var y = 16.0; y < size.height * 0.55; y += spacing) {
      for (var x = 16.0; x < size.width; x += spacing) {
        canvas.drawCircle(Offset(x, y), 1.6, paint);
      }
    }
  }

  @override
  bool shouldRepaint(covariant CustomPainter oldDelegate) => false;
}
