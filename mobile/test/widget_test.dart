import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:roamnet_mobile/main.dart';
import 'package:roamnet_mobile/services/api_client.dart';
import 'package:shared_preferences/shared_preferences.dart';

class _FakeRoamnetApi extends RoamnetApi {
  bool registered = false;
  bool hasSub = false;

  @override
  Future<void> login({required String phone, required String password}) async {
    if (!registered) {
      throw Exception('Invalid credentials');
    }
    accessToken = 'test-token';
    phoneOrEmail = phone;
  }

  @override
  Future<void> register({
    required String name,
    required String phone,
    required String password,
  }) async {
    registered = true;
    displayName = name;
    accessToken = 'test-token';
    phoneOrEmail = phone;
  }

  @override
  Future<List<PlanItem>> getPlans() async => [
        PlanItem(
          id: 'plan-1',
          name: 'Quick 3 Hours',
          priceCents: 100000,
          currency: 'UGX',
          durationSeconds: 10800,
          speedLimitKbps: 15000,
          active: true,
        ),
        PlanItem(
          id: 'plan-2',
          name: 'Daily Unlimited',
          priceCents: 250000,
          currency: 'UGX',
          durationSeconds: 86400,
          speedLimitKbps: 25000,
          active: true,
        ),
      ];

  @override
  Future<List<NodeItem>> getNodes() async => const [
        NodeItem(
          routerId: 'rtr-1',
          name: 'rtr-kampala-01',
          site: 'Kampala Central',
          status: 'online',
          bandwidthMbps: 250,
        ),
      ];

  @override
  Future<VpnConnectionInfo> connectVpn() async {
    if (!hasSub) {
      throw Exception('subscription not found');
    }
    return VpnConnectionInfo(
      subscriptionId: 'sub-1',
      exitRouterName: 'rtr-kampala-01',
      exitRouterSite: 'Kampala Central',
      expiresAt: (DateTime.now().millisecondsSinceEpoch ~/ 1000) + 86400,
      wireguardConfig: '[Interface]',
    );
  }

  @override
  Future<SubscriptionInfo> purchasePlan({
    required PlanItem plan,
    required String paymentReference,
  }) async {
    hasSub = true;
    return SubscriptionInfo(
      subscriptionId: 'sub-1',
      planId: plan.id,
      planName: plan.name,
      expiresAt: (DateTime.now().millisecondsSinceEpoch ~/ 1000) + 86400,
      status: 'active',
    );
  }
}

void main() {
  testWidgets(
    'Full flow: Carrier badge -> GET PACKAGE -> MoMo PIN prompt -> Payment Confirmed -> Connected',
    (WidgetTester tester) async {
      SharedPreferences.setMockInitialValues({});
      final fakeApi = _FakeRoamnetApi();
      await tester.pumpWidget(RoamnetMobileApp(api: fakeApi));

      await tester.pump(const Duration(milliseconds: 2700));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 500));

      await tester.tap(find.text('Get Started'));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 400));

      await tester.enterText(
        find.byKey(const ValueKey('phone_field')),
        '772123456',
      );
      await tester.pump();
      expect(find.byKey(const ValueKey('carrier_mtn')), findsOneWidget);

      await tester.enterText(
        find.byKey(const ValueKey('phone_field')),
        '701648706',
      );
      await tester.pump();
      expect(find.byKey(const ValueKey('carrier_airtel')), findsOneWidget);

      await tester.tap(find.text('Continue'));
      await tester.pump();

      await tester.enterText(find.byKey(const ValueKey('otp_field')), '1234');
      await tester.pump();
      await tester.tap(find.text('Continue'));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 200));

      await tester.enterText(
        find.byKey(const ValueKey('name_field')),
        'Robotics',
      );
      await tester.pump();
      await tester.tap(find.text('Continue'));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 400));

      expect(find.text('CONNECT'), findsOneWidget);

      await tester.tap(find.byKey(const ValueKey('connect_power_button')));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 300));

      await tester
          .ensureVisible(find.byKey(const ValueKey('buy_package_button')));
      await tester.tap(find.byKey(const ValueKey('buy_package_button')));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 300));

      expect(find.text('Mobile Money Payment'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('momo_pay_button')));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 300));

      // Waiting for Mobile Money PIN dialog!
      expect(find.text('Waiting for Mobile Money PIN'), findsOneWidget);
      await tester.enterText(
        find.byKey(const ValueKey('momo_pin_field')),
        '2580',
      );
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey('confirm_momo_pin_button')));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 300));

      // Payment Confirmed!
      expect(find.text('Payment Confirmed!'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('payment_done_button')));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 300));

      // Back on Home in Connected state!
      expect(find.text('STOP'), findsOneWidget);
    },
  );

  testWidgets(
    'Already logged-in session skips Welcome & Auth and goes straight to HomeScreen',
    (WidgetTester tester) async {
      SharedPreferences.setMockInitialValues({
        'roamnet_access_token': 'saved-jwt-token',
        'roamnet_phone': '+256701648706',
      });
      final fakeApi = _FakeRoamnetApi();
      await tester.pumpWidget(RoamnetMobileApp(api: fakeApi));

      await tester.pump(const Duration(milliseconds: 2700));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 500));

      expect(find.text('Welcome'), findsNothing);
      expect(find.text('CONNECT'), findsOneWidget);
    },
  );
}
