import 'dart:convert';
import 'package:http/http.dart' as http;
import 'package:shared_preferences/shared_preferences.dart';

const String defaultApiBaseUrl = String.fromEnvironment(
  'API_BASE_URL',
  defaultValue: 'http://127.0.0.1:8081',
);

class PlanItem {
  final String id;
  final String name;
  final int priceCents;
  final String currency;
  final int durationSeconds;
  final int speedLimitKbps;
  final bool active;

  PlanItem({
    required this.id,
    required this.name,
    required this.priceCents,
    required this.currency,
    required this.durationSeconds,
    required this.speedLimitKbps,
    required this.active,
  });

  factory PlanItem.fromJson(Map<String, dynamic> j) => PlanItem(
        id: j['id'] as String,
        name: j['name'] as String,
        priceCents: (j['price_cents'] as num).toInt(),
        currency: j['currency'] as String,
        durationSeconds: (j['duration_seconds'] as num).toInt(),
        speedLimitKbps: (j['speed_limit_kbps'] as num).toInt(),
        active: j['active'] as bool,
      );

  String get formattedPrice =>
      '$currency ${(priceCents / 100).toStringAsFixed(0)}';

  String get formattedDuration {
    final hours = (durationSeconds / 3600).round();
    if (hours < 24) return '$hours hr${hours == 1 ? '' : 's'}';
    final days = (hours / 24).round();
    return '$days day${days == 1 ? '' : 's'}';
  }

  String get formattedSpeed => '${(speedLimitKbps / 1000).round()} Mbps';
}

class SubscriptionInfo {
  final String subscriptionId;
  final String planId;
  final String planName;
  final int expiresAt;
  final String status;

  SubscriptionInfo({
    required this.subscriptionId,
    required this.planId,
    required this.planName,
    required this.expiresAt,
    required this.status,
  });
}

class VpnConnectionInfo {
  final String subscriptionId;
  final String exitRouterName;
  final String exitRouterSite;
  final int expiresAt;
  final String wireguardConfig;

  VpnConnectionInfo({
    required this.subscriptionId,
    required this.exitRouterName,
    required this.exitRouterSite,
    required this.expiresAt,
    required this.wireguardConfig,
  });

  factory VpnConnectionInfo.fromJson(Map<String, dynamic> j) =>
      VpnConnectionInfo(
        subscriptionId: j['subscription_id'] as String,
        exitRouterName: j['exit_router_name'] as String,
        exitRouterSite: j['exit_router_site'] as String,
        expiresAt: (j['expires_at'] as num).toInt(),
        wireguardConfig: j['wireguard_config'] as String,
      );
}

class NodeItem {
  final String routerId;
  final String name;
  final String site;
  final String status;
  final int bandwidthMbps;

  const NodeItem({
    required this.routerId,
    required this.name,
    required this.site,
    required this.status,
    required this.bandwidthMbps,
  });

  bool get isOnline => status.toLowerCase() == 'online';

  factory NodeItem.fromJson(Map<String, dynamic> j) => NodeItem(
        routerId: (j['router_id'] ?? '') as String,
        name: (j['name'] ?? '') as String,
        site: (j['site'] ?? '') as String,
        status: (j['status'] ?? 'offline') as String,
        bandwidthMbps: ((j['bandwidth_mbps'] ?? 100) as num).toInt(),
      );
}

class RoamnetApi {
  static const _kAccessToken = 'roamnet_access_token';
  static const _kRefreshToken = 'roamnet_refresh_token';
  static const _kPhone = 'roamnet_phone';
  static const _kDisplayName = 'roamnet_display_name';

  final String baseUrl;
  String? accessToken;
  String? refreshToken;
  String? phoneOrEmail;
  String? displayName;

  RoamnetApi({this.baseUrl = defaultApiBaseUrl});

  bool get isAuthenticated =>
      accessToken != null && (accessToken ?? '').isNotEmpty;

  Future<bool> restoreSession() async {
    try {
      final prefs = await SharedPreferences.getInstance();
      final savedAccess = prefs.getString(_kAccessToken);
      if (savedAccess == null || savedAccess.isEmpty) {
        return false;
      }
      accessToken = savedAccess;
      refreshToken = prefs.getString(_kRefreshToken);
      phoneOrEmail = prefs.getString(_kPhone);
      displayName = prefs.getString(_kDisplayName);
      return true;
    } catch (_) {
      return false;
    }
  }

  Future<void> _persistSession() async {
    try {
      final prefs = await SharedPreferences.getInstance();
      if (accessToken != null) {
        await prefs.setString(_kAccessToken, accessToken ?? '');
      }
      if (refreshToken != null) {
        await prefs.setString(_kRefreshToken, refreshToken ?? '');
      }
      if (phoneOrEmail != null) {
        await prefs.setString(_kPhone, phoneOrEmail ?? '');
      }
      if (displayName != null) {
        await prefs.setString(_kDisplayName, displayName ?? '');
      }
    } catch (_) {}
  }

  /// Normalizes a phone number into a valid backend identity,
  /// or passes through an email address as-is.
  static String normalizeIdentifier(String raw) {
    final trimmed = raw.trim();
    if (trimmed.contains('@')) return trimmed;
    final digits = trimmed.replaceAll(RegExp(r'[^0-9+]'), '');
    final clean = digits.startsWith('+') ? digits.substring(1) : digits;
    return '$clean@phone.roamnet.local';
  }

  Map<String, String> _headers() => {
        'Content-Type': 'application/json',
        if (accessToken != null) 'Authorization': 'Bearer $accessToken',
      };

  Future<bool> _trySilentReauth() async {
    final phone = phoneOrEmail;
    if (phone == null || phone.isEmpty) return false;
    final digits = phone.replaceAll(RegExp(r'\D'), '');
    if (digits.isEmpty) return false;
    final secret = 'roamnet-otp-$digits';
    try {
      await login(phone: phone, password: secret);
      return true;
    } catch (_) {
      try {
        await register(
          name: (displayName ?? 'Customer').trim().isEmpty
              ? 'Customer'
              : (displayName ?? 'Customer'),
          phone: phone,
          password: secret,
        );
        return true;
      } catch (_) {
        return false;
      }
    }
  }

  Future<void> login({required String phone, required String password}) async {
    final identifier = normalizeIdentifier(phone);
    final res = await http.post(
      Uri.parse('$baseUrl/auth/login'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({'email': identifier, 'password': password}),
    );
    final body = jsonDecode(res.body) as Map<String, dynamic>;
    if (res.statusCode >= 400) {
      throw Exception(body['error'] ?? 'Sign in failed (${res.statusCode})');
    }
    accessToken = body['access_token'] as String;
    refreshToken = body['refresh_token'] as String;
    phoneOrEmail = phone.trim();
    await _persistSession();
  }

  Future<void> register({
    required String name,
    required String phone,
    required String password,
  }) async {
    final identifier = normalizeIdentifier(phone);
    final res = await http.post(
      Uri.parse('$baseUrl/users'),
      headers: {'Content-Type': 'application/json'},
      body: jsonEncode({
        'email': identifier,
        'display_name': name.trim(),
        'password': password,
      }),
    );
    if (res.statusCode >= 400) {
      final body = jsonDecode(res.body) as Map<String, dynamic>;
      throw Exception(
        body['error'] ?? 'Registration failed (${res.statusCode})',
      );
    }
    displayName = name.trim();
    await login(phone: phone, password: password);
  }

  Future<List<PlanItem>> getPlans() async {
    final res =
        await http.get(Uri.parse('$baseUrl/plans'), headers: _headers());
    if (res.statusCode >= 400) {
      throw Exception('Failed to load plans (${res.statusCode})');
    }
    final list = jsonDecode(res.body) as List<dynamic>;
    return list
        .map((e) => PlanItem.fromJson(e as Map<String, dynamic>))
        .where((p) => p.active)
        .toList();
  }

  Future<List<NodeItem>> getNodes() async {
    final res =
        await http.get(Uri.parse('$baseUrl/nodes'), headers: _headers());
    if (res.statusCode >= 400) {
      throw Exception('Failed to load nodes (${res.statusCode})');
    }
    final list = jsonDecode(res.body) as List<dynamic>;
    return list
        .map((e) => NodeItem.fromJson(e as Map<String, dynamic>))
        .toList();
  }

  Future<void> updateDisplayName(String newName) async {
    displayName = newName.trim();
    await _persistSession();
  }

  Future<SubscriptionInfo> purchasePlan({
    required PlanItem plan,
    required String paymentReference,
  }) async {
    var res = await http.post(
      Uri.parse('$baseUrl/subscriptions/purchase'),
      headers: _headers(),
      body: jsonEncode({
        'plan_id': plan.id,
        'payment_reference': paymentReference,
      }),
    );
    if (res.statusCode == 401 && await _trySilentReauth()) {
      res = await http.post(
        Uri.parse('$baseUrl/subscriptions/purchase'),
        headers: _headers(),
        body: jsonEncode({
          'plan_id': plan.id,
          'payment_reference': paymentReference,
        }),
      );
    }
    final body = jsonDecode(res.body) as Map<String, dynamic>;
    if (res.statusCode >= 400) {
      throw Exception(body['error'] ?? 'Purchase failed (${res.statusCode})');
    }
    return SubscriptionInfo(
      subscriptionId: body['subscription_id'] as String,
      planId: body['plan_id'] as String,
      planName: plan.name,
      expiresAt: (body['expires_at'] as num).toInt(),
      status: body['status'] as String,
    );
  }

  Future<VpnConnectionInfo> connectVpn() async {
    var res = await http.post(
      Uri.parse('$baseUrl/vpn/connect'),
      headers: _headers(),
      body: jsonEncode({}),
    );
    if (res.statusCode == 401 && await _trySilentReauth()) {
      res = await http.post(
        Uri.parse('$baseUrl/vpn/connect'),
        headers: _headers(),
        body: jsonEncode({}),
      );
    }
    final body = jsonDecode(res.body) as Map<String, dynamic>;
    if (res.statusCode >= 400) {
      throw Exception(
        body['error'] ?? 'Could not connect (${res.statusCode})',
      );
    }
    return VpnConnectionInfo.fromJson(body);
  }

  void signOut() {
    accessToken = null;
    refreshToken = null;
    phoneOrEmail = null;
    displayName = null;
    SharedPreferences.getInstance().then((prefs) {
      prefs.remove(_kAccessToken);
      prefs.remove(_kRefreshToken);
      prefs.remove(_kPhone);
      prefs.remove(_kDisplayName);
    }).catchError((_) {});
  }
}
