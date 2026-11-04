import 'package:leaklens_engine/leaklens_engine.dart';
import 'package:test/test.dart';

const String _awsKey = 'AKIAIOSFODNN7EXAMPLE';
const String _jwt =
    'eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.'
    'dozjgNryP4J3jVmNHl0w5N_XgL0n3I9PlFUP0THsR8U';
const String _mask = RedactionPolicy.maskCharacter;

ScanResult _scan(
  String text, {
  LeakLensEngine? engine,
  bool allowTruncation = true,
}) {
  final request = ScanRequest(text: SecretValue.fromString(text));
  return (engine ?? LeakLensEngine()).scan(
    request,
    allowTruncation: allowTruncation,
  );
}

void main() {
  group('SecretValue', () {
    test('never reveals the raw value through toString', () {
      const raw = 'super-secret-value';
      final secret = SecretValue.fromString(raw);

      expect(secret.toString(), isNot(contains(raw)));
      expect(secret.toString(), contains('18 chars'));
      expect(secret.reveal(), raw);
      expect(secret.length, 18);
      expect(secret.runeLength, 18);
    });

    test('counts runes, not UTF-16 code units', () {
      final secret = SecretValue.fromString('\u{1F600}abc');
      expect(secret.length, 5);
      expect(secret.runeLength, 4);
    });
  });

  group('RedactionPolicy', () {
    const policy = RedactionPolicy();

    test('uses fixed 8/12/16 masks and never reveals characters', () {
      expect(policy.redact(''), _mask * 8);
      expect(policy.redact('short'), _mask * 12);
      expect(policy.redact('a' * 16), _mask * 12);
      expect(policy.redact('a' * 17), _mask * 16);
      for (final value in <String>['a', 'abcdefgh', 'a' * 17]) {
        expect(policy.redact(value), isNot(contains('a')));
      }
    });

    test('preserves line breaks and indentation for block values', () {
      const raw = '\n  MIIEowIBAAKCAQEA\n  QWERTYUIOP\n';
      final redacted = policy.redact(
        raw,
        style: RedactionStyle.preserveLineBreaks,
      );

      expect(redacted.split('\n'), hasLength(raw.split('\n').length));
      expect(redacted, isNot(contains('MIIEow')));
      expect(redacted, isNot(contains('QWERTY')));
      expect(redacted, contains('  $_mask$_mask'));
    });
  });

  group('builtin rules', () {
    test('detects an AWS access key and masks every character', () {
      final result = _scan('token\n$_awsKey\n');

      expect(result.findings, hasLength(1));
      final finding = result.findings.single;
      expect(finding.ruleId, 'aws.access_key_id');
      expect(finding.lineNumber, 2);
      expect(finding.redactedText, _mask * 16);
      expect(result.redactedDocument, isNot(contains(_awsKey)));
      expect(finding.toString(), isNot(contains(_awsKey)));
    });

    test('detects each known token family', () {
      final cases = <String, String>{
        'aws.access_key_id': _awsKey,
        'github.token': 'ghp_${'a' * 36}',
        'google.api_key': 'AIza${'b' * 35}',
        'slack.token': 'xoxb-${'1' * 12}',
        'stripe.secret_key': 'sk_live_${'c' * 24}',
        'stripe.publishable_key': 'pk_test_${'d' * 24}',
        'jwt.token': _jwt,
        'openai.api_key': 'sk-proj-${'e' * 40}',
        'anthropic.api_key': 'sk-ant-${'f' * 24}',
        'azure.storage_key': 'AccountKey=${'g' * 40}',
        'twilio.api_key': 'SK${'a' * 32}',
        'sendgrid.api_key': 'SG.${'h' * 22}.${'i' * 43}',
        'npm.token': 'npm_${'j' * 36}',
        'pypi.token': 'pypi-${'k' * 50}',
        'gitlab.token': 'glpat-${'l' * 20}',
        'discord.webhook':
            'https://discord.com/api/webhooks/${'1' * 18}/${'m' * 50}',
        'telegram.bot_token': '${'1' * 9}:${'n' * 35}',
        'shopify.access_token': 'shpat_${'a' * 32}',
        'digitalocean.token': 'dop_v1_${'b' * 64}',
        'huggingface.token': 'hf_${'o' * 34}',
        'groq.api_key': 'gsk_${'p' * 52}',
      };

      cases.forEach((ruleId, value) {
        final result = _scan(value);
        expect(
          result.findings.map((Finding finding) => finding.ruleId),
          contains(ruleId),
          reason: 'expected $ruleId for $value',
        );
        expect(result.redactedDocument, isNot(contains(value)));
      });
    });

    test('preserves PEM markers while masking the body', () {
      const pem =
          '-----BEGIN RSA PRIVATE KEY-----\n'
          'MIIEowIBAAKCAQEA1234567890abcdef\n'
          'QWERTYUIOPASDFGHJKLZXCVBNM\n'
          '-----END RSA PRIVATE KEY-----';
      final result = _scan(pem);

      expect(result.findings, hasLength(1));
      expect(result.findings.single.ruleId, 'private_key.pem');
      final redacted = result.redactedDocument;
      expect(redacted, contains('-----BEGIN RSA PRIVATE KEY-----'));
      expect(redacted, contains('-----END RSA PRIVATE KEY-----'));
      expect(redacted, isNot(contains('MIIEow')));
      expect(redacted, isNot(contains('QWERTY')));
      expect(redacted.split('\n'), hasLength(pem.split('\n').length));
    });

    test('treats the last @ as the userinfo separator in a URI', () {
      const uri = 'postgres://admin:p@ssw0rd@db.internal:5432/app';
      final result = _scan(uri);

      expect(result.findings, hasLength(1));
      expect(result.findings.single.ruleId, 'database.password');
      final redacted = result.redactedDocument;
      expect(redacted, contains('postgres://admin:'));
      expect(redacted, contains('@db.internal:5432/app'));
      expect(redacted, isNot(contains('p@ssw0rd')));
    });

    test('ignores credential-like key names that are not secrets', () {
      const text =
          'MONKEY=abcdefghijklmnop1234\n'
          'TOKENIZER=abcdefghijklmnop1234\n'
          'PUBLIC_KEY=abcdefghijklmnop1234\n'
          'AUTHOR=abcdefghijklmnop1234\n';
      final result = _scan(text);

      expect(result.findings, isEmpty);
      expect(result.isClean, isTrue);
    });

    test('flags a high-entropy value under a sensitive key', () {
      final result = _scan('API_KEY=abcdefghijklmnop1234');

      expect(result.findings, hasLength(1));
      expect(result.findings.single.ruleId, 'env.high_entropy');
      expect(result.findings.single.severity, Severity.high);
      expect(result.redactedDocument, isNot(contains('abcdefghijklmnop1234')));
    });
  });

  group('overlap resolution', () {
    test(
      'merges two rules matching the same span and keeps the specific one',
      () {
        final result = _scan('API_KEY=$_jwt');

        expect(result.findings, hasLength(1));
        expect(result.findings.single.ruleId, 'jwt.token');
        expect(result.redactedDocument, isNot(contains(_jwt)));
      },
    );

    test('masks every secret on a shared context line', () {
      const second = 'AKIAABCDEFGHIJKLMNOP';
      final result = _scan('$_awsKey $second');

      expect(result.findings, hasLength(2));
      for (final finding in result.findings) {
        expect(finding.contextLine, isNotNull);
        expect(finding.contextLine, isNot(contains('AKIA')));
      }
    });
  });

  group('scan sources', () {
    test('QR payloads are scanned and redacted like any other source', () {
      final result = LeakLensEngine().scan(
        ScanRequest(
          text: SecretValue.fromString(
            'postgres://admin:S3cretP%40ss@db.internal:5432/prod',
          ),
          source: ScanSource.qr,
        ),
      );

      expect(result.findings, isNotEmpty);
      expect(result.redactedDocument, isNot(contains('S3cretP')));
      expect(result.redactedDocument, contains(_mask));
    });
  });

  group('line handling', () {
    test('indexes CRLF documents correctly', () {
      final result = _scan('first\r\nsecond\r\n$_awsKey\r\nfourth');

      expect(result.findings.single.lineNumber, 3);
      expect(result.findings.single.contextLine, isNot(contains('\r')));
    });

    test('expands spans that would split a surrogate pair', () {
      final engine = LeakLensEngine(
        rules: const <DetectionRule>[_EmojiSpanRule()],
      );
      final result = _scan('\u{1F600}X', engine: engine);

      expect(result.findings.single.startIndex, 0);
      expect(result.findings.single.endIndex, 3);
      expect(result.redactedDocument, isNot(contains('\u{1F600}')));
    });
  });

  group('limits and failures', () {
    test('truncates oversized input and flags the result', () {
      final engine = LeakLensEngine(
        limits: const ScanLimits(maxCharacters: 10),
      );
      final result = _scan(_awsKey, engine: engine);

      expect(result.truncated, isTrue);
      expect(result.scannedCharacters, 10);
      expect(result.findings, isEmpty);
    });

    test('throws InputTooLargeFailure when truncation is disabled', () {
      final engine = LeakLensEngine(
        limits: const ScanLimits(maxCharacters: 10),
      );

      expect(
        () => _scan(_awsKey, engine: engine, allowTruncation: false),
        throwsA(isA<InputTooLargeFailure>()),
      );
    });

    test('throws EmptyInputFailure for whitespace-only input', () {
      expect(() => _scan('   \n\t'), throwsA(isA<EmptyInputFailure>()));
    });

    test('isolates a rule that exceeds its match budget', () {
      final engine = LeakLensEngine(
        rules: <DetectionRule>[const _FloodRule(), ...builtinRules],
        limits: const ScanLimits(maxMatchesPerRule: 3),
      );
      final result = _scan(_awsKey, engine: engine);

      expect(
        result.ruleFailures.map((RuleFailure failure) => failure.reason),
        contains('match_limit'),
      );
      expect(result.findings.single.ruleId, 'aws.access_key_id');
    });
  });
}

final class _FloodRule extends DetectionRule {
  const _FloodRule()
    : super(
        id: 'test.flood',
        name: 'Flood',
        severity: Severity.low,
        explanation: 'test',
        mitigation: 'test',
      );

  @override
  Iterable<RawMatch> detect(RuleContext context) sync* {
    for (var i = 0; i < 100; i++) {
      context.checkBudget();
      yield RawMatch(
        rule: this,
        start: i,
        end: i + 1,
        secret: SecretValue.fromString('x'),
      );
    }
  }
}

final class _EmojiSpanRule extends DetectionRule {
  const _EmojiSpanRule()
    : super(
        id: 'test.emoji',
        name: 'Emoji span',
        severity: Severity.high,
        explanation: 'test',
        mitigation: 'test',
      );

  @override
  Iterable<RawMatch> detect(RuleContext context) sync* {
    if (context.text.length >= 3) {
      yield RawMatch(
        rule: this,
        start: 1,
        end: 3,
        secret: SecretValue.fromString('X'),
      );
    }
  }
}
