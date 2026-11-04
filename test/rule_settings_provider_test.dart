import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:leak_lens/providers/rule_settings_provider.dart';
import 'package:shared_preferences/shared_preferences.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  setUp(() {
    SharedPreferences.setMockInitialValues(<String, Object>{});
  });

  group('RuleSettingsController', () {
    test('defaults to every bundled detector', () async {
      final container = ProviderContainer();
      addTearDown(container.dispose);

      final enabled = container.read(ruleSettingsProvider);
      await pumpEventQueue();

      expect(enabled, allRuleIds);
      expect(enabled.length, greaterThan(1));
    });

    test('disabling a detector removes only its rule id', () async {
      final container = ProviderContainer();
      addTearDown(container.dispose);
      final controller = container.read(ruleSettingsProvider.notifier);
      await pumpEventQueue();

      const target = 'aws.access_key_id';
      await controller.setEnabled(target, false);

      final enabled = container.read(ruleSettingsProvider);
      expect(enabled, isNot(contains(target)));
      expect(enabled, contains('github.token'));
      expect(enabled.length, allRuleIds.length - 1);
    });

    test('never allows the last detector to be disabled', () async {
      final container = ProviderContainer();
      addTearDown(container.dispose);
      final controller = container.read(ruleSettingsProvider.notifier);
      await pumpEventQueue();

      final ids = allRuleIds.toList(growable: false);
      for (var i = 0; i < ids.length - 1; i++) {
        await controller.setEnabled(ids[i], false);
      }
      expect(container.read(ruleSettingsProvider), hasLength(1));

      await controller.setEnabled(ids.last, false);
      expect(container.read(ruleSettingsProvider), hasLength(1));
      expect(container.read(ruleSettingsProvider), contains(ids.last));
    });

    test('persists rule ids only, never scan content', () async {
      final container = ProviderContainer();
      addTearDown(container.dispose);
      final controller = container.read(ruleSettingsProvider.notifier);
      await pumpEventQueue();

      await controller.setEnabled('slack.token', false);

      final prefs = await SharedPreferences.getInstance();
      final stored = prefs.getStringList('enabled_rule_ids_v1');
      expect(stored, isNotNull);
      expect(stored, isNot(contains('slack.token')));
      expect(stored!.every(allRuleIds.contains), isTrue);
      for (final value in stored) {
        expect(value, matches(RegExp(r'^[a-z0-9_]+\.[a-z0-9_]+$')));
      }
    });

    test('restores a stored subset and ignores unknown ids', () async {
      SharedPreferences.setMockInitialValues(<String, Object>{
        'enabled_rule_ids_v1': <String>[
          'aws.access_key_id',
          'not.a.rule',
          'jwt.token',
        ],
      });
      final container = ProviderContainer();
      addTearDown(container.dispose);

      container.read(ruleSettingsProvider);
      await pumpEventQueue();

      final enabled = container.read(ruleSettingsProvider);
      expect(enabled, <String>{'aws.access_key_id', 'jwt.token'});
    });

    test('an empty stored set falls back to the full catalogue', () async {
      SharedPreferences.setMockInitialValues(<String, Object>{
        'enabled_rule_ids_v1': <String>[],
      });
      final container = ProviderContainer();
      addTearDown(container.dispose);

      container.read(ruleSettingsProvider);
      await pumpEventQueue();

      expect(container.read(ruleSettingsProvider), allRuleIds);
    });

    test('enableAll restores the full catalogue', () async {
      final container = ProviderContainer();
      addTearDown(container.dispose);
      final controller = container.read(ruleSettingsProvider.notifier);
      await pumpEventQueue();

      await controller.setEnabled('aws.access_key_id', false);
      expect(
        container.read(ruleSettingsProvider).length,
        allRuleIds.length - 1,
      );

      await controller.enableAll();
      expect(container.read(ruleSettingsProvider), allRuleIds);
    });
  });
}
