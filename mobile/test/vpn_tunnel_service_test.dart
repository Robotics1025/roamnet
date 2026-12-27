import 'package:flutter_test/flutter_test.dart';
import 'package:roamnet_mobile/services/vpn_tunnel_service.dart';

void main() {
  test('extractEndpoint parses Endpoint from WireGuard config', () {
    const config = '''
# PeerId = user-1
[Interface]
PrivateKey = abc=
Address = 10.66.0.2/32

[Peer]
PublicKey = def=
Endpoint = vpn.roamnet.test:51820
AllowedIPs = 0.0.0.0/0, ::/0
''';
    expect(VpnTunnelService.extractEndpoint(config), 'vpn.roamnet.test:51820');
  });

  test('extractEndpoint throws FormatException when Endpoint is missing', () {
    const config = '''
[Interface]
PrivateKey = abc=
''';
    expect(
      () => VpnTunnelService.extractEndpoint(config),
      throwsA(isA<FormatException>()),
    );
  });
}
