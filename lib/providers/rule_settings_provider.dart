import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:leaklens_engine/leaklens_engine.dart';
import 'package:shared_preferences/shared_preferences.dart';

/// Every detector shipped in the bundled catalogue.
final Set<String> allRuleIds = Set<String>.unmodifiable(
  builtinRules.map((DetectionRule rule) => rule.id),
);

const String _prefsKey = 'enabled_rule_ids_v1';

/// Detector IDs enabled for scanning.
///
/// This is the only preference stored on disk besides the theme. It contains
/// rule identifiers such as `aws.access_key_id`, never scan content.
final ruleSettingsProvider =
    NotifierProvider<RuleSettingsController, Set<String>>(
      RuleSettingsController.new,
    );

final class RuleSettingsController extends Notifier<Set<String>> {
  @override
  Set<String> build() {
    unawaited(_restore());
    return allRuleIds;
  }

  Future<void> _restore() async {
    try {
      final prefs = await SharedPreferences.getInstance();
      final stored = prefs.getStringList(_prefsKey);
      if (stored == null) {
        return;
      }
      final valid = stored.where(allRuleIds.contains).toSet();
      // A corrupt or fully-disabled stored set must never produce a clean
      // verdict from zero detectors. Fall back to the full catalogue.
      if (valid.isEmpty || !ref.mounted) {
        return;
      }
      // Do not clobber a change the user made while the read was in flight.
      if (state.length != allRuleIds.length) {
        return;
      }
      state = valid;
    } catch (_) {
      // A failed preference read must not block scanning.
    }
  }

  bool isEnabled(String ruleId) => state.contains(ruleId);

  Future<void> setEnabled(String ruleId, bool enabled) async {
    if (!allRuleIds.contains(ruleId)) {
      return;
    }
    final next = Set<String>.of(state);
    if (enabled) {
      if (!next.add(ruleId)) {
        return;
      }
    } else {
      // Never allow the last detector to be turned off.
      if (next.length <= 1 || !next.remove(ruleId)) {
        return;
      }
    }
    state = next;
    await _persist(next);
  }

  Future<void> enableAll() async {
    if (state.length == allRuleIds.length) {
      return;
    }
    state = allRuleIds;
    await _persist(allRuleIds);
  }

  Future<void> _persist(Set<String> ids) async {
    try {
      final prefs = await SharedPreferences.getInstance();
      await prefs.setStringList(_prefsKey, ids.toList()..sort());
    } catch (_) {
      // The in-memory setting still applies for this session.
    }
  }
}
