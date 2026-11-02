/// Severity of a detected credential leak.
///
/// Kept deliberately small and ordered: the numeric weight is used to resolve
/// overlapping findings deterministically.
enum Severity {
  low,
  medium,
  high;

  /// Human-readable label, independent of presentation.
  String get label {
    switch (this) {
      case Severity.low:
        return 'LOW';
      case Severity.medium:
        return 'MEDIUM';
      case Severity.high:
        return 'HIGH';
    }
  }

  /// Higher weight wins when findings overlap.
  int get weight {
    switch (this) {
      case Severity.low:
        return 0;
      case Severity.medium:
        return 1;
      case Severity.high:
        return 2;
    }
  }

  /// Returns the more severe of [a] and [b].
  static Severity max(Severity a, Severity b) => a.weight >= b.weight ? a : b;
}
