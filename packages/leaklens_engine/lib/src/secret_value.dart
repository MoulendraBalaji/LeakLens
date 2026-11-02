/// Wraps raw secret material so it cannot leak through casual interpolation,
/// logging, analytics, or error reporting.
///
/// Access to the raw value is deliberately explicit via [reveal] so every call
/// site is easy to audit. Presentation code must never call [reveal].
final class SecretValue {
  const SecretValue._(this._raw);

  /// Creates a secret wrapper around [raw].
  factory SecretValue.fromString(String raw) => SecretValue._(raw);

  /// An empty secret.
  static const SecretValue empty = SecretValue._('');

  final String _raw;

  bool get isEmpty => _raw.isEmpty;

  bool get isNotEmpty => _raw.isNotEmpty;

  /// Length in UTF-16 code units.
  int get length => _raw.length;

  /// Length in Unicode scalar values.
  int get runeLength => _raw.runes.length;

  /// Explicit, auditable access to the raw value.
  ///
  /// Never call this from UI, logging, analytics, clipboard, or error paths.
  String reveal() => _raw;

  @override
  String toString() => 'SecretValue(redacted, $length chars)';

  @override
  bool operator ==(Object other) => other is SecretValue && other._raw == _raw;

  @override
  int get hashCode => _raw.hashCode;
}
