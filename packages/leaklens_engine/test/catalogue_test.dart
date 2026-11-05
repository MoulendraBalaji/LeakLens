import 'package:leaklens_engine/leaklens_engine.dart';
import 'package:test/test.dart';

/// Guards the declarative catalogue itself, independently of individual
/// detector fixtures.
void main() {
  final rules = builtinRules;

  group('catalogue structure', () {
    test('ships at least 26 detectors', () {
      expect(rules.length, greaterThanOrEqualTo(26));
    });

    test('rule ids are unique and namespaced', () {
      final ids = rules.map((DetectionRule rule) => rule.id).toList();
      expect(ids.toSet(), hasLength(ids.length));

      final shape = RegExp(r'^[a-z0-9_]+(\.[a-z0-9_]+)+$');
      for (final id in ids) {
        expect(shape.hasMatch(id), isTrue, reason: 'bad rule id: $id');
      }
    });

    test('every rule has actionable metadata', () {
      for (final rule in rules) {
        expect(rule.name.trim(), isNotEmpty, reason: rule.id);
        expect(
          rule.explanation.trim().length,
          greaterThan(20),
          reason: rule.id,
        );
        expect(rule.mitigation.trim().length, greaterThan(10), reason: rule.id);
      }
    });

    test('the catalogue cannot be mutated at runtime', () {
      expect(
        () => rules.add(
          RegexRule(
            id: 'test.injected',
            name: 'Injected',
            severity: Severity.low,
            explanation: 'Should never be added to the shipped catalogue.',
            mitigation: 'Remove the injected rule.',
            pattern: RegExp('never-matches'),
          ),
        ),
        throwsUnsupportedError,
      );
    });

    test('every rule is a supported declarative type', () {
      for (final rule in rules) {
        expect(
          rule,
          anyOf(
            isA<RegexRule>(),
            isA<EnvEntropyRule>(),
            isA<ConnectionUriRule>(),
            isA<PemBlockRule>(),
          ),
          reason: rule.id,
        );
      }
    });
  });

  group('catalogue behaviour', () {
    const benign =
        'The quick brown fox jumps over the lazy dog. '
        'Release notes: improved typography and faster rendering.';
    final engine = LeakLensEngine();

    test('does not fire on ordinary prose', () {
      final result = engine.scan(
        ScanRequest(text: SecretValue.fromString(benign)),
      );
      expect(result.findings, isEmpty);
      expect(result.isClean, isTrue);
    });

    test('does not throw on an empty rule surface', () {
      final context = RuleContext(
        text: '',
        lines: LineIndex.from(''),
        limits: const ScanLimits(),
      );
      for (final rule in rules) {
        context.beginRule();
        expect(rule.detect(context), isEmpty, reason: rule.id);
      }
    });

    test('is deterministic for the same document', () {
      const document =
          'token=AKIAIOSFODNN7EXAMPLE\n'
          'password: "p@ssw0rd-value"\n';
      final first = engine.scan(
        ScanRequest(text: SecretValue.fromString(document)),
      );
      final second = engine.scan(
        ScanRequest(text: SecretValue.fromString(document)),
      );

      expect(
        first.findings.map((Finding finding) => finding.id).toList(),
        second.findings.map((Finding finding) => finding.id).toList(),
      );
      expect(first.redactedDocument, second.redactedDocument);
    });

    test('every finding points at a catalogue rule', () {
      const document =
          'AWS_ACCESS_KEY_ID=AKIAIOSFODNN7EXAMPLE\n'
          'postgres://admin:p@ssw0rd@db.internal:5432/app\n'
          'Authorization: Bearer abcdefghijklmnopqrstuvwxyz012345\n';
      final result = engine.scan(
        ScanRequest(text: SecretValue.fromString(document)),
      );

      final catalogue = rules.map((DetectionRule rule) => rule.id).toSet();
      expect(result.findings, isNotEmpty);
      for (final finding in result.findings) {
        expect(catalogue, contains(finding.ruleId));
      }
    });
  });

  group('catalogue never leaks the raw sample', () {
    final samples = <String, ({String document, String secret})>{
      'aws.access_key_id': (
        document: 'AKIAIOSFODNN7EXAMPLE',
        secret: 'AKIAIOSFODNN7EXAMPLE',
      ),
      'aws.secret_access_key': (
        document: 'aws_secret_access_key = ${'A' * 40}',
        secret: 'A' * 40,
      ),
      'github.token': (document: 'ghp_${'a' * 36}', secret: 'ghp_${'a' * 36}'),
      'google.api_key': (
        document: 'AIza${'b' * 35}',
        secret: 'AIza${'b' * 35}',
      ),
      'slack.token': (document: 'xoxb-${'1' * 12}', secret: 'xoxb-${'1' * 12}'),
      'stripe.secret_key': (
        document: 'sk_live_${'c' * 24}',
        secret: 'sk_live_${'c' * 24}',
      ),
      'stripe.publishable_key': (
        document: 'pk_test_${'d' * 24}',
        secret: 'pk_test_${'d' * 24}',
      ),
      'private_key.pem': (
        document:
            '-----BEGIN RSA PRIVATE KEY-----\n'
            'MIIEowIBAAKCAQEA1234567890abcdef\n'
            'QWERTYUIOPASDFGHJKLZXCVBNM\n'
            '-----END RSA PRIVATE KEY-----',
        secret: 'MIIEowIBAAKCAQEA1234567890abcdef',
      ),
      'jwt.token': (
        document:
            'eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.'
            'dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U',
        secret:
            'eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.'
            'dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U',
      ),
      'database.password': (
        document: 'postgres://admin:p@ssw0rd@db.internal:5432/app',
        secret: 'p@ssw0rd',
      ),
      'http.bearer': (
        document: 'Authorization: Bearer abcdefghijklmnopqrstuvwxyz012345',
        secret: 'abcdefghijklmnopqrstuvwxyz012345',
      ),
      'openai.api_key': (
        document: 'sk-proj-${'e' * 40}',
        secret: 'sk-proj-${'e' * 40}',
      ),
      'anthropic.api_key': (
        document: 'sk-ant-${'f' * 24}',
        secret: 'sk-ant-${'f' * 24}',
      ),
      'azure.storage_key': (
        document: 'AccountKey=${'g' * 40}',
        secret: 'g' * 40,
      ),
      'twilio.api_key': (document: 'SK${'a' * 32}', secret: 'SK${'a' * 32}'),
      'sendgrid.api_key': (
        document: 'SG.${'h' * 22}.${'i' * 43}',
        secret: 'SG.${'h' * 22}.${'i' * 43}',
      ),
      'npm.token': (document: 'npm_${'j' * 36}', secret: 'npm_${'j' * 36}'),
      'pypi.token': (document: 'pypi-${'k' * 50}', secret: 'pypi-${'k' * 50}'),
      'gitlab.token': (
        document: 'glpat-${'l' * 20}',
        secret: 'glpat-${'l' * 20}',
      ),
      'discord.webhook': (
        document: 'https://discord.com/api/webhooks/${'1' * 18}/${'m' * 50}',
        secret: 'https://discord.com/api/webhooks/${'1' * 18}/${'m' * 50}',
      ),
      'telegram.bot_token': (
        document: '${'1' * 9}:${'n' * 35}',
        secret: '${'1' * 9}:${'n' * 35}',
      ),
      'shopify.access_token': (
        document: 'shpat_${'a' * 32}',
        secret: 'shpat_${'a' * 32}',
      ),
      'digitalocean.token': (
        document: 'dop_v1_${'b' * 64}',
        secret: 'dop_v1_${'b' * 64}',
      ),
      'huggingface.token': (
        document: 'hf_${'o' * 34}',
        secret: 'hf_${'o' * 34}',
      ),
      'groq.api_key': (document: 'gsk_${'p' * 52}', secret: 'gsk_${'p' * 52}'),
      'env.high_entropy': (
        document: 'API_KEY=abcdefghijklmnop1234',
        secret: 'abcdefghijklmnop1234',
      ),
    };

    test('every catalogue rule has a fixture', () {
      final fixtureIds = samples.keys.toSet();
      final catalogueIds = rules.map((DetectionRule rule) => rule.id).toSet();
      expect(fixtureIds, catalogueIds);
    });

    for (final entry in samples.entries) {
      test('${entry.key} detects and fully redacts its sample', () {
        final result = LeakLensEngine().scan(
          ScanRequest(text: SecretValue.fromString(entry.value.document)),
        );

        expect(
          result.findings.map((Finding finding) => finding.ruleId),
          contains(entry.key),
        );
        expect(result.redactedDocument, isNot(contains(entry.value.secret)));
        for (final finding in result.findings) {
          expect(finding.redactedText, isNot(contains(entry.value.secret)));
          expect(
            finding.contextLine ?? '',
            isNot(contains(entry.value.secret)),
          );
          expect(finding.toString(), isNot(contains(entry.value.secret)));
        }
      });
    }
  });
}
