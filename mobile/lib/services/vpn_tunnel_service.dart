import 'dart:async';
import 'package:flutter/foundation.dart';
import 'package:wireguard_flutter/wireguard_flutter.dart';

export 'package:wireguard_flutter/wireguard_flutter.dart' show VpnStage;

class VpnTunnelService {
  VpnTunnelService._();
  static final VpnTunnelService instance = VpnTunnelService._();

  static const String _interfaceName = 'roamnet_wg';
  static const String _providerBundleId = 'com.roamnet.roamnetMobile.VPN';

  bool _initialized = false;

  bool get isSupported => !kIsWeb;

  Stream<VpnStage> get stageStream {
    if (!isSupported) return const Stream<VpnStage>.empty();
    try {
      return WireGuardFlutter.instance.vpnStageSnapshot;
    } catch (_) {
      return const Stream<VpnStage>.empty();
    }
  }

  Future<void> _ensureInitialized() async {
    if (!isSupported) {
      throw UnsupportedError('WireGuard VPN is not supported on web.');
    }
    if (_initialized) return;
    await WireGuardFlutter.instance.initialize(interfaceName: _interfaceName);
    _initialized = true;
  }

  static String extractEndpoint(String wgQuickConfig) {
    for (final rawLine in wgQuickConfig.split('\n')) {
      final line = rawLine.trim();
      if (line.isEmpty || line.startsWith('#')) continue;
      final eq = line.indexOf('=');
      if (eq <= 0) continue;
      final key = line.substring(0, eq).trim().toLowerCase();
      if (key == 'endpoint') {
        final value = line.substring(eq + 1).trim();
        if (value.isNotEmpty) return value;
      }
    }
    throw const FormatException('WireGuard config is missing an Endpoint.');
  }

  Future<void> connect(String wgQuickConfig) async {
    final endpoint = extractEndpoint(wgQuickConfig);
    await _ensureInitialized();
    await WireGuardFlutter.instance.startVpn(
      serverAddress: endpoint,
      wgQuickConfig: wgQuickConfig,
      providerBundleIdentifier: _providerBundleId,
    );
  }

  Future<void> disconnect() async {
    if (!isSupported || !_initialized) return;
    await WireGuardFlutter.instance.stopVpn();
  }
}
